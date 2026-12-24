//! Tjeneren til Blogeditor.
//!
//! Én prosess som eier alt Zoo Code ikke gjør: flaten med editoren,
//! innleggene, veien til WordPress og innstillingene til agentene. Den
//! starter code-server og sender `/ide/` videre dit, så Blogeditor har
//! én adresse.
//!
//! Agentene rører aldri programmet. De har ingen terminal og ingen
//! filer: alt de gjør, går gjennom MCP-tjeneren `blogeditor` (`mcp.rs`).
//! Containeren har verken `docker.sock`, `~/dev` eller nøkler til GitHub.

mod api;
mod arbeidskopi;
mod bro;
mod epost;
mod hugr;
mod innboks;
mod innlogging;
mod innstillinger;
mod kjor;
mod mcp;
mod opphav;
mod proxy;
mod samtaler;
mod wp;

use std::{
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, DefaultBodyLimit, Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{any, delete, get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tower_http::services::{ServeDir, ServeFile};

pub struct Oppsett {
    pub port: u16,
    /// Blogeditors data utenfor Git: innleggene, innstillingene og samtalene.
    pub data: PathBuf,
    /// Hjemmemappen til brukeren code-server kjører som.
    pub hjem: PathBuf,
    /// Fasiten for agentene og reglene deres.
    pub hugr: PathBuf,
    pub flate: PathBuf,
    pub opper_base: String,
    /// Fila med nøkkelen til Opper, levert av Bitvordr. I containeren
    /// leses den én gang, som root, før tjeneren går over til brukeren
    /// code-server kjører som (`bli_vanlig_bruker`). En ny nøkkel gjelder
    /// da etter en omstart. Blogeditor starter også før nøkkelen er levert.
    pub opper_fil: PathBuf,
    /// Adressen code-server lytter på inne i containeren.
    pub ide: String,
    /// Tailscale-brukerne som slipper inn. Tom liste: alle på tailnettet.
    pub brukere: Vec<String>,
    /// Adressene til rutr-gateway på nettet til Blogeditor. Kall derfra
    /// kommer fra `blogeditor.kode15.app`, og krever innlogging gjennom
    /// Kontakter. Tom: Blogeditor nås bare gjennom Tailscale Serve.
    pub rutr: Vec<IpAddr>,
    /// Adressene kall gjennom den publiserte porten kommer fra (Tailscale
    /// Serve). Bare derfra gjelder overskriften fra Tailscale. Tom: fra
    /// alle andre enn rutr.
    pub serve: Vec<IpAddr>,
    /// Adressen til WordPress, uten `/wp-json`. Tom: ikke koblet til.
    pub wp_base: String,
    /// Navnet på nettstedet, slik flaten viser det.
    pub wp_navn: String,
    /// Bare i prøven: der hentes bildefilene, i stedet for på adressen
    /// WordPress oppgir. Prøve-WordPress har en adresse på tailnettet, som
    /// containeren ikke når.
    pub wp_filer: String,
    /// Sandkassen: koblet til prøve-WordPress, ikke til kode15.no. Flaten sier det i stripen.
    pub sandkasse: bool,
    /// Adressen til leveransen hos drengen `epost`, over Øst-Vest. Der
    /// ligger brevene til Autoblog (`epost.rs`). Tom: ikke koblet til.
    pub epost_base: String,
}

impl Oppsett {
    /// Nøkkelen til Opper. `None` når Bitvordr ikke har levert den.
    pub fn opper_nokkel(&self) -> Option<String> {
        if let Some(n) = OPPER_NOKKEL.get() {
            return Some(n.clone());
        }
        std::fs::read_to_string(&self.opper_fil).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
    }
}

#[derive(Default)]
pub struct Tilstand {
    /// Modusen neste samtale starter i.
    pub agent: String,
}

/// Det Blogeditor husker fra gang til gang.
#[derive(Default, Serialize, Deserialize)]
pub struct Lagret {
    #[serde(default)]
    pub agent: String,
}

pub struct App {
    pub o: Oppsett,
    /// Mot Opper og WordPress.
    pub http: reqwest::Client,
    /// Mot code-server og for strømmer: følger ikke omdirigeringer og
    /// har ingen frist på hele svaret.
    pub ide_http: reqwest::Client,
    pub t: Mutex<Tilstand>,
    pub modeller: Mutex<Option<(Instant, Vec<innstillinger::Modell>)>>,
    /// Veien fra agentene til editoren i vinduet.
    pub bro: bro::Bro,
    pub inn: Arc<innlogging::Innlogging>,
    /// Brevene som venter på Autoblog.
    pub epost: epost::Epost,
}

impl App {
    pub async fn lagre_tilstand(&self) {
        let lagret = Lagret { agent: self.t.lock().await.agent.clone() };
        if let Ok(tekst) = serde_json::to_string_pretty(&lagret) {
            let _ = std::fs::write(self.o.data.join("tilstand.json"), tekst + "\n");
        }
    }
}

fn miljo(navn: &str, standard: &str) -> String {
    std::env::var(navn).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| standard.to_string())
}

/// Nøkkelen til Opper, lest som root før tjeneren byttet bruker.
static OPPER_NOKKEL: OnceLock<String> = OnceLock::new();

/// Startet som root (i containeren): les nøkkelen til Opper, og gå over
/// til brukeren code-server kjører som. Nøkkelen ligger i en mappe bare
/// root kan åpne, så en terminal i code-server når den ikke. Etter
/// byttet kan prosessen ikke leses av andre prosesser med samme bruker.
fn bli_vanlig_bruker() -> anyhow::Result<()> {
    if unsafe { libc::geteuid() } != 0 {
        return Ok(());
    }
    let fil = miljo("BLOGEDITOR_OPPER_FIL", "/run/secrets/opper/TOKEN-VALUE");
    if let Some(n) = std::fs::read_to_string(&fil).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) {
        let _ = OPPER_NOKKEL.set(n);
    }
    let id: u32 = miljo("BLOGEDITOR_UID", "1000").parse()?;
    let grupper = [id as libc::gid_t, 100];
    unsafe {
        if libc::setgroups(grupper.len(), grupper.as_ptr()) != 0 || libc::setgid(id) != 0 || libc::setuid(id) != 0 {
            anyhow::bail!("Fikk ikke byttet til bruker {id}: {}", std::io::Error::last_os_error());
        }
        if libc::setuid(0) == 0 {
            anyhow::bail!("Tjeneren kunne bli root igjen etter byttet.");
        }
    }
    let hjem = miljo("BLOGEDITOR_HJEM_TIL", "/home/coder");
    std::env::set_var("HOME", &hjem);
    std::env::set_var("USER", "coder");
    Ok(())
}

fn main() -> anyhow::Result<()> {
    bli_vanlig_bruker()?;
    tokio::runtime::Builder::new_multi_thread().enable_all().build()?.block_on(kjor())
}

async fn kjor() -> anyhow::Result<()> {
    let o = Oppsett {
        port: miljo("BLOGEDITOR_PORT", "8510").parse()?,
        data: PathBuf::from(miljo("BLOGEDITOR_DATA", "/data")),
        hjem: PathBuf::from(miljo("HOME", "/home/coder")),
        hugr: PathBuf::from(miljo("BLOGEDITOR_HUGR", "/opt/blogeditor/hugr")),
        flate: PathBuf::from(miljo("BLOGEDITOR_FLATE", "/opt/blogeditor/flate")),
        opper_base: miljo("OPPER_BASE", "https://api.opper.ai/v3/compat"),
        opper_fil: PathBuf::from(miljo("BLOGEDITOR_OPPER_FIL", "/run/secrets/opper/TOKEN-VALUE")),
        ide: miljo("BLOGEDITOR_IDE", "127.0.0.1:8080"),
        serve: miljo("BLOGEDITOR_SERVE", "").split(',').filter_map(|a| a.trim().parse().ok()).collect(),
        rutr: miljo("BLOGEDITOR_RUTR", "").split(',').filter_map(|a| a.trim().parse().ok()).collect(),
        brukere: miljo("BLOGEDITOR_BRUKERE", "").split(',').map(|b| b.trim().to_lowercase()).filter(|b| !b.is_empty()).collect(),
        wp_base: miljo("WORDPRESS_BASE", ""),
        wp_navn: miljo("WORDPRESS_NAVN", "WordPress"),
        wp_filer: miljo("WORDPRESS_FILER", ""),
        sandkasse: miljo("BLOGEDITOR_SANDKASSE", "") == "ja",
        epost_base: miljo("EPOST_BASE", "").trim_end_matches('/').to_string(),
    };
    std::fs::create_dir_all(&o.data)?;
    if o.opper_nokkel().is_none() {
        eprintln!("Nøkkelen til Opper mangler ({}). Editoren virker, men agentene svarer ikke før Bitvordr har levert shared/opper.", o.opper_fil.display());
    }

    let http = reqwest::Client::builder().user_agent("blogeditor").timeout(Duration::from_secs(60)).build()?;
    let ide_http = reqwest::Client::builder().user_agent("blogeditor").redirect(reqwest::redirect::Policy::none()).build()?;

    let forrige: Lagret = std::fs::read_to_string(o.data.join("tilstand.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let app = Arc::new(App {
        o,
        http,
        ide_http,
        t: Mutex::new(Tilstand { agent: forrige.agent }),
        modeller: Mutex::new(None),
        bro: bro::Bro::default(),
        inn: innlogging::Innlogging::fra_miljo(),
        epost: epost::Epost::default(),
    });

    hugr::skriv_alt(&app).await?;
    if app.modeller.lock().await.is_none() {
        // Uten modellene fra Opper får Zoo Code pris 0, og taket på
        // kostnad teller ingenting. Oppsettet skrives på nytt når de kommer.
        let app = app.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(30)).await;
                if app.o.opper_nokkel().is_none() || innstillinger::modeller(&app).await.is_empty() {
                    continue;
                }
                match hugr::skriv_alt(&app).await {
                    Ok(()) => eprintln!("Modellene fra Opper er hentet. Oppsettet til Zoo Code er skrevet på nytt med prisene."),
                    Err(e) => eprintln!("Oppsettet til Zoo Code ble ikke skrevet på nytt: {e}"),
                }
                break;
            }
        });
    }

    // Brevene til Autoblog. Epost sier fra når det kommer et nytt.
    if !app.o.epost_base.is_empty() {
        tokio::spawn(epost::vakt(app.clone()));
    }

    if miljo("BLOGEDITOR_START_IDE", "1") == "1" {
        let mut barn = tokio::process::Command::new("code-server")
            .args(["--bind-addr", &app.o.ide, "--auth", "none", "--disable-telemetry", "--disable-update-check"])
            .arg(hugr::arbeidsmappe(&app))
            .env("BLOGEDITOR_HJEM", app.o.hjem.join(".blogeditor"))
            .kill_on_drop(true)
            .spawn()?;
        tokio::spawn(async move {
            let status = barn.wait().await;
            eprintln!("code-server stoppet ({status:?}). Blogeditor avslutter, så Docker starter containeren på nytt.");
            std::process::exit(1);
        });
    }

    let ruter = Router::new()
        .route("/healthz", get(|| async { "ok\n" }))
        .route("/oidc/logg-inn", get(innlogging::logg_inn))
        .route("/oidc/tilbake", get(innlogging::tilbake))
        .route("/oidc/fornyet", get(innlogging::fornyet))
        .route("/oidc/logg-ut", get(innlogging::logg_ut))
        .route("/api/ta-over", post(innlogging::ta_over))
        .route("/api/tilstand", get(api::tilstand))
        .route("/api/innstillinger", get(api::les_innstillinger).put(api::sett_innstillinger))
        .route("/api/modeller", get(api::modeller))
        .route("/api/agent", post(api::sett_agent))
        .route("/api/kontekst", post(api::kontekst))
        .route("/api/stopp", post(api::stopp))
        .route("/api/oppdrag", post(api::oppdrag))
        .route("/api/zoo", get(api::zoo))
        .route("/api/samtaler", get(api::samtaler))
        .route("/api/samtaler/{id}/aapne", post(api::aapne_samtale))
        .route("/api/samtaler/{id}", delete(api::slett_samtale))
        // Filene brukeren laster opp til samtalen. axum tar ellers ikke
        // imot mer enn 2 MB.
        .route("/api/opplast", post(api::opplast).layer(DefaultBodyLimit::max(innboks::MAKS_BYTES + 1024)))
        .route("/api/innboks", get(api::innboks))
        .route("/api/innboks/{id}", delete(api::slett_opplastet))
        .route("/api/innboks/{id}/sett-inn", post(api::sett_inn_opplastet))
        .route("/api/innboks/{id}/{fil}", get(api::opplastet_fil))
        // Innlegget: WordPress, arbeidskopiene og broen fra agentene.
        .route("/api/wp/{*sti}", any(wp::videre).layer(DefaultBodyLimit::max(wp::MAKS_BYTES + 1024)))
        .route("/api/wp-bilde/{id}", get(wp::bilde))
        .route("/api/arbeidskopier", get(arbeidskopi::liste))
        .route("/api/arbeidskopier/{nokkel}", get(arbeidskopi::les).put(arbeidskopi::skriv).delete(arbeidskopi::slett).layer(DefaultBodyLimit::max(16 * 1024 * 1024)))
        // Oppdrag til Autoblog på e-post: vekkingen fra epost, og det
        // flaten gjør med et brev som venter.
        .route("/epost/ny-post", post(epost::vekket))
        .route("/api/epost/{uid}", get(epost::les).delete(epost::legg_bort))
        .route("/api/epost/{uid}/forbered", post(epost::forbered))
        .route("/api/epost/{uid}/start", post(epost::start))
        .route("/api/bro/neste", get(bro::neste))
        .route("/api/bro/svar", post(bro::svar).layer(DefaultBodyLimit::max(8 * 1024 * 1024)))
        .route("/intern/opper/{*rest}", any(proxy::opper))
        .route("/mcp", post(mcp::kall).get(mcp::ikke_stotte).delete(mcp::ikke_stotte))
        .route("/mcp/les", post(mcp::kall_les).get(mcp::ikke_stotte).delete(mcp::ikke_stotte))
        .route("/ide", any(proxy::ide))
        .route("/ide/", any(proxy::ide))
        .route("/ide/{*rest}", any(proxy::ide))
        .nest_service("/flate", ServeDir::new(&app.o.flate))
        .route_service("/", ServeFile::new(app.o.flate.join("index.html")))
        .layer(middleware::from_fn_with_state(app.clone(), adgang))
        .with_state(app.clone());

    let adresse = SocketAddr::from(([0, 0, 0, 0], app.o.port));
    let lytter = tokio::net::TcpListener::bind(adresse).await?;
    eprintln!("Blogeditor lytter på {adresse}");
    axum::serve(lytter, ruter.into_make_service_with_connect_info::<SocketAddr>()).await?;
    Ok(())
}

/// Tailscale-brukeren i forespørselen, med små bokstaver. Tom når den mangler.
pub fn tailscale_bruker(h: &axum::http::HeaderMap) -> String {
    h.get("tailscale-user-login").and_then(|v| v.to_str().ok()).map(|v| v.trim().to_lowercase()).unwrap_or_default()
}

/// Hvem som slipper inn.
///
/// - `/intern/` og `/mcp` er bare for prosessene i containeren, og de
///   når ikke noe annet. En terminal i code-server kan derfor ikke kalle
///   WordPress forbi sjekken av hvem som publiserer.
/// - `/epost/ny-post` er vekkingen fra drengen `epost` over Øst-Vest.
///   Den slipper bare inn fra rutr-gateway med `X-Rutr-Drengr: epost`.
///   Rutr-gateway setter overskriften selv, og fjerner den på alt som
///   kommer fra `blogeditor.kode15.app` (norm «rutr», regel 2).
/// - Andre kall fra rutr-gateway kommer fra `blogeditor.kode15.app`, og
///   krever en økt fra Kontakter med `blogeditor:redigere`
///   (`innlogging.rs`). Overskriften fra Tailscale gjelder ikke for dem.
/// - Resten kommer gjennom Tailscale Serve, som fører opp hvem brukeren
///   er. Er `BLOGEDITOR_BRUKERE` satt, slipper bare de inn. Tailscale
///   fjerner overskriften fra det nettleseren sender, så den kan ikke
///   settes utenfra. Den som har skall på raven, kan sette den selv.
/// - Én skriver om gangen. En annen får 423 til hen tar over.
/// - Kall som endrer noe, og WebSocket, slipper ikke inn fra andre sider
///   enn Blogeditor selv (se `opphav`).
async fn adgang(State(app): State<Arc<App>>, ConnectInfo(fra): ConnectInfo<SocketAddr>, mut foresporsel: Request, neste: Next) -> Response {
    let sti = foresporsel.uri().path().to_string();
    let prosess = sti.starts_with("/intern/") || sti == "/mcp" || sti.starts_with("/mcp/");
    if opphav::fremmed(foresporsel.method(), foresporsel.headers()) {
        return (StatusCode::FORBIDDEN, "Blogeditor tar ikke imot kall fra andre sider.\n").into_response();
    }
    if sti == "/healthz" {
        return neste.run(foresporsel).await;
    }
    if sti == "/epost/ny-post" {
        let fra_epost = app.o.rutr.contains(&fra.ip()) && foresporsel.headers().get("x-rutr-drengr").is_some_and(|v| v.as_bytes() == b"epost");
        if fra_epost && foresporsel.method() == axum::http::Method::POST {
            return neste.run(foresporsel).await;
        }
        return (StatusCode::FORBIDDEN, "Bare for drengen epost, over Øst-Vest.\n").into_response();
    }
    if fra.ip().is_loopback() {
        if prosess {
            return neste.run(foresporsel).await;
        }
        return (StatusCode::FORBIDDEN, "Prosessene i Blogeditor når bare /intern/ og /mcp.\n").into_response();
    }
    if prosess {
        return (StatusCode::FORBIDDEN, "Bare for prosessene i Blogeditor.\n").into_response();
    }
    let h = foresporsel.headers();
    let person = if app.o.rutr.contains(&fra.ip()) {
        if sti.starts_with("/oidc/") || sti.starts_with("/flate/") {
            return neste.run(foresporsel).await;
        }
        let sti_og_sporring = foresporsel.uri().path_and_query().map(|p| p.as_str().to_string()).unwrap_or(sti.clone());
        match app.inn.person(h, false).await {
            None => return innlogging::uten_okt(&app, h, &sti_og_sporring),
            Some((p, _)) if !p.kan_bruke => return innlogging::uten_tilgang(h, &p),
            Some((p, _)) => p,
        }
    } else if !app.o.serve.is_empty() && !app.o.serve.contains(&fra.ip()) {
        return (StatusCode::FORBIDDEN, "Blogeditor nås gjennom blogeditor.kode15.app eller Tailscale Serve.\n").into_response();
    } else {
        let bruker = tailscale_bruker(h);
        if !app.o.brukere.is_empty() && !app.o.brukere.contains(&bruker) {
            return (StatusCode::FORBIDDEN, "Blogeditor er ikke åpen for denne brukeren.\n").into_response();
        }
        innlogging::Person { id: format!("tailscale:{bruker}"), navn: bruker.clone(), epost: bruker, kan_bruke: true, kan_publisere: true, kilde: innlogging::Kilde::Tailscale }
    };
    // Siden selv, filene til flaten og «Ta over» når også den som venter.
    // Tilstanden sier hvem som skriver.
    let venter = sti == "/" || sti.starts_with("/flate/") || sti == "/api/ta-over";
    if sti == "/api/tilstand" {
        let annen = app.inn.hold(&person);
        foresporsel.extensions_mut().insert(innlogging::Opptatt(annen));
    } else if !venter {
        if let Some(annen) = app.inn.hold(&person) {
            return innlogging::opptatt(foresporsel.headers(), &annen);
        }
    }
    foresporsel.extensions_mut().insert(person);
    neste.run(foresporsel).await
}

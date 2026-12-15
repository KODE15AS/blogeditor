//! Tjeneren til Ravnkodr.
//!
//! Én prosess som eier alt Zoo Code ikke gjør: stripen over chatten,
//! lista over Prosjekter, GitHub-appen, Docker og innstillingene til
//! agentene. Den starter code-server og sender `/ide/` videre dit, så
//! Ravnkodr har én adresse.

mod api;
mod github;
mod hugr;
mod innboks;
mod innstillinger;
mod mcp;
mod nettleser;
mod opphav;
mod prosjekt;
mod proxy;
mod samtaler;
mod sigma;

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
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
    /// Porten der websiden til Prosjektet ligger på roten. Se `proxy::web_rot`.
    pub webport: u16,
    /// Adressen nettleseren når den porten på, gjennom Tailscale Serve.
    /// Tom når den ikke er satt opp: da åpner «Egen fane» `/web/`.
    pub web_adresse: String,
    /// `~/dev` på raven, montert på samme sti i containeren.
    pub dev: PathBuf,
    /// Ravnkodrs egne data utenfor Git: innstillinger, tilstand og samtalene.
    pub data: PathBuf,
    /// Hjemmemappen til brukeren code-server kjører som.
    pub hjem: PathBuf,
    /// Fasiten for agentene, reglene og malen for nye Prosjekter.
    pub hugr: PathBuf,
    pub flate: PathBuf,
    /// Prosjektgruppen velgeren står på første gang.
    pub org: String,
    /// SSH-aliaset arbeidskopiene i `~/dev` bruker mot GitHub (norm «cursor»).
    pub git_alias: String,
    pub opper_base: String,
    pub opper_nokkel: String,
    /// Adressen code-server lytter på inne i containeren.
    pub ide: String,
    /// Tailscale-brukerne som slipper inn. Tom liste: alle på tailnettet.
    pub brukere: Vec<String>,
    /// Docker-nettet websidene til Prosjektene nås på. Se `prosjekt::finn_web`.
    pub webnett: String,
    /// Adressen og prefikset Ravnkodr har på det nettet. `None` når
    /// Ravnkodr ikke står på det, og da vises ingen webside.
    pub webnett_adresse: Option<(Ipv4Addr, u8)>,
    /// Node, som kjører nettleseren til agentene (`nettleser.rs`).
    /// code-server har sin egen, og den brukes.
    pub node: String,
}

/// En agent har bedt om å bygge et Prosjekt som er i drift, og venter
/// på at brukeren svarer i stripen. Se `mcp::bygg`.
pub struct Byggesporsmaal {
    pub nr: u64,
    pub spurt: Instant,
    pub svar: Option<bool>,
}

#[derive(Default, Clone, Serialize)]
pub struct Container {
    /// ingen, bygger, kjorer, stoppet eller feilet
    pub tilstand: String,
    pub melding: String,
    /// Prosjektet har en Compose-fil i roten, og kan startes herfra.
    pub compose: bool,
    /// Hvor mange containere som kjører.
    pub antall: usize,
}

/// Et Prosjekt hos GitHub: Prosjektgruppen og repoet.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Hvem {
    pub gruppe: String,
    pub repo: String,
}

/// Websiden til Prosjektet: der containeren svarer, sett fra Ravnkodr.
#[derive(Clone, PartialEq)]
pub struct Web {
    /// `adresse:port` på nettet for websidene.
    pub maal: String,
    /// Containeren som er koblet på nettet, slik Docker kjenner den.
    pub container: String,
    /// Da containeren sist startet. Stripen laster websiden på nytt
    /// når den endrer seg.
    pub start: String,
}

#[derive(Default)]
pub struct Tilstand {
    /// Mappen i `~/dev` til Prosjektet som er åpent.
    pub aapent: Option<String>,
    pub hvem: Option<Hvem>,
    /// Containeren kjørte da Prosjektet ble åpnet: den er i drift, og
    /// Ravnkodr stopper den ikke.
    pub kjorte_ved_aapning: bool,
    /// Brukeren har bedt om at det som er startet herfra, blir stående.
    pub behold: bool,
    /// Mappene til Prosjektene Ravnkodr stoppet da de ble forlatt. De
    /// startes igjen når de åpnes.
    pub stoppet_her: Vec<String>,
    /// Prosjektgruppen velgeren sist sto på.
    pub sist_gruppe: String,
    /// Commitene hos GitHub som arbeidskopien mangler. `None`: ikke kjent.
    pub bak: Option<u32>,
    /// Noe brukeren bør vite om Prosjektet som er åpent.
    pub varsel: String,
    /// Modusen neste samtale starter i.
    pub agent: String,
    pub container: Container,
    /// Det siste Docker skrev da containeren ble bygget og startet.
    pub byggelogg: String,
    /// Teller opp for hver start, så en gammel start ikke skriver over en ny.
    pub start_nr: u64,
    pub web: Option<Web>,
    /// Spørsmålet om å sette Prosjektet i drift, mens det venter på svar.
    pub bygg_spurt: Option<Byggesporsmaal>,
    pub bygg_nr: u64,
}

pub struct App {
    pub o: Oppsett,
    /// Mot GitHub og Opper.
    pub http: reqwest::Client,
    /// Mot code-server: følger ikke omdirigeringer, de skal til nettleseren.
    pub ide_http: reqwest::Client,
    pub gh: github::GitHub,
    pub t: Mutex<Tilstand>,
    /// Én om gangen åpner, lukker, lager og sletter Prosjekter.
    pub bytte: Mutex<()>,
    pub modeller: Mutex<Option<(Instant, Vec<innstillinger::Modell>)>>,
    /// Repoene i hver Prosjektgruppe. Nøkkelen er navnet med små bokstaver.
    pub repoer: Mutex<HashMap<String, (Instant, Vec<github::Repo>)>>,
    /// Nettleseren til agentene, mens den er i bruk.
    pub nettleser: Mutex<Option<nettleser::Okt>>,
}

fn miljo(navn: &str, standard: &str) -> String {
    std::env::var(navn).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| standard.to_string())
}

fn les_hemmelighet(navn: &str) -> anyhow::Result<String> {
    let sti = miljo(&format!("RAVNKODR_{}_FIL", navn.to_uppercase()), &format!("/run/secrets/{navn}"));
    let tekst = std::fs::read_to_string(&sti).map_err(|e| anyhow::anyhow!("leser ikke {sti}: {e}"))?;
    Ok(tekst.trim().to_string())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let dev = PathBuf::from(miljo("RAVNKODR_DEV", "/home/cadify/dev"));
    let webnett = miljo("RAVNKODR_WEBNETT", "ravnkodr_web");
    let o = Oppsett {
        port: miljo("RAVNKODR_PORT", "8500").parse()?,
        webport: miljo("RAVNKODR_WEBPORT", "8501").parse()?,
        web_adresse: miljo("RAVNKODR_WEB_ADRESSE", ""),
        data: PathBuf::from(miljo("RAVNKODR_DATA", dev.join("ravnkodr/data").to_str().unwrap_or_default())),
        dev,
        hjem: PathBuf::from(miljo("HOME", "/home/coder")),
        hugr: PathBuf::from(miljo("RAVNKODR_HUGR", "/opt/ravnkodr/hugr")),
        flate: PathBuf::from(miljo("RAVNKODR_FLATE", "/opt/ravnkodr/flate")),
        org: miljo("RAVNKODR_ORG", "Ravnkodr"),
        git_alias: miljo("RAVNKODR_GIT_ALIAS", "github-kode15"),
        opper_base: miljo("OPPER_BASE", "https://api.opper.ai/v3/compat"),
        opper_nokkel: les_hemmelighet("opper_api_key")?,
        ide: miljo("RAVNKODR_IDE", "127.0.0.1:8080"),
        brukere: miljo("RAVNKODR_BRUKERE", "").split(',').map(|b| b.trim().to_lowercase()).filter(|b| !b.is_empty()).collect(),
        webnett_adresse: prosjekt::egen_adresse(&miljo("RAVNKODR_CONTAINER", &miljo("HOSTNAME", "")), &webnett).await,
        webnett,
        node: miljo("RAVNKODR_NODE", "/usr/lib/code-server/lib/node"),
    };
    std::fs::create_dir_all(&o.data)?;

    let http = reqwest::Client::builder().user_agent("ravnkodr").timeout(Duration::from_secs(60)).build()?;
    let gh = github::GitHub::ny(
        miljo("GITHUB_APP_ID", ""),
        &les_hemmelighet("github_app_key")?,
        http.clone(),
    )?;
    let ide_http = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build()?;

    let forrige = prosjekt::les_tilstand(&o.data);
    let app = Arc::new(App {
        o,
        http,
        ide_http,
        gh,
        t: Mutex::new(Tilstand {
            agent: forrige.agent,
            kjorte_ved_aapning: forrige.kjorte_ved_aapning,
            behold: forrige.behold,
            stoppet_her: forrige.stoppet_her,
            sist_gruppe: forrige.sist_gruppe,
            ..Default::default()
        }),
        bytte: Mutex::new(()),
        modeller: Mutex::new(None),
        repoer: Mutex::new(HashMap::new()),
        nettleser: Mutex::new(None),
    });

    hugr::git_oppsett(&app).await?;
    // Prosjektet som var åpent da Ravnkodr sist gikk ned, er åpent igjen.
    // Containeren til Prosjektet lever sitt eget liv og røres ikke her.
    let aapent = forrige.aapent.filter(|r| prosjekt::mappe(&app, r).join(".git").is_dir());
    let mut hvem = aapent.as_ref().and_then(|m| forrige.hvem.clone().or_else(|| prosjekt::hvem_for_mappe(&app, m)));
    // Uten å vite hvilket repo mappen hører til, kan den ikke åpnes.
    let aapent = aapent.filter(|_| hvem.is_some());
    if let (Some(mappenavn), Some(h)) = (&aapent, hvem.as_mut()) {
        // Gruppen skrives slik GitHub skriver den.
        if let Ok(g) = app.gh.gruppe(&h.gruppe).await {
            h.gruppe = g.navn;
        }
        prosjekt::flytt_samtalene(&app, mappenavn);
    }
    {
        let mut t = app.t.lock().await;
        t.aapent = aapent.clone();
        t.hvem = hvem;
    }
    hugr::skriv_alt(&app).await?;
    if let Some(mappenavn) = aapent {
        prosjekt::les_container(&app, &mappenavn).await;
    }

    // Containeren til Prosjektet kan stoppe eller startes utenfra, for
    // eksempel av en agent i terminalen. Stripen skal vise det som er
    // sant.
    {
        let app = app.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(5)).await;
                let aapent = app.t.lock().await.aapent.clone();
                if let Some(mappenavn) = aapent {
                    prosjekt::les_container(&app, &mappenavn).await;
                }
                nettleser::rydd(&app).await;
            }
        });
    }

    if miljo("RAVNKODR_START_IDE", "1") == "1" {
        let mut barn = tokio::process::Command::new("code-server")
            .args(["--bind-addr", &app.o.ide, "--auth", "none", "--disable-telemetry", "--disable-update-check"])
            .arg(app.o.hjem.join(".ravnkodr/tom"))
            .env("RAVNKODR_HJEM", app.o.hjem.join(".ravnkodr"))
            .kill_on_drop(true)
            .spawn()?;
        tokio::spawn(async move {
            let status = barn.wait().await;
            eprintln!("code-server stoppet ({status:?}). Ravnkodr avslutter, så Docker starter containeren på nytt.");
            std::process::exit(1);
        });
    }

    let ruter = Router::new()
        .route("/healthz", get(|| async { "ok\n" }))
        .route("/api/tilstand", get(api::tilstand))
        .route("/api/grupper", get(api::grupper))
        .route("/api/prosjekter", get(api::prosjekter).post(api::nytt))
        .route("/api/prosjekter/{gruppe}/{repo}/aapne", post(api::aapne))
        .route("/api/prosjekter/{gruppe}/{repo}", delete(api::slett))
        .route("/api/hent", post(api::hent))
        .route("/api/ramme", get(api::ramme))
        .route("/api/lukk", post(api::lukk))
        .route("/api/innstillinger", get(api::les_innstillinger).put(api::sett_innstillinger))
        .route("/api/modeller", get(api::modeller))
        .route("/api/agent", post(api::sett_agent))
        .route("/api/stopp", post(api::stopp))
        .route("/api/oppdrag", post(api::oppdrag))
        .route("/api/vis", post(api::vis))
        .route("/api/zoo", get(api::zoo))
        .route("/api/prosjekter/{gruppe}/{repo}/usikret", get(api::usikret))
        .route("/api/samtaler", get(api::samtaler))
        .route("/api/samtaler/{id}/aapne", post(api::aapne_samtale))
        .route("/api/samtaler/{id}", delete(api::slett_samtale))
        .route("/api/sigma", get(api::sigmaer))
        .route("/api/sigma/inn", post(api::sigma_inn))
        .route("/api/sigma/ut", post(api::sigma_ut))
        .route("/api/sigma/sok", get(api::sok_sigma))
        .route("/api/sigma/lagre", post(api::lagre_sigma))
        .route("/api/sigma/fil", get(api::les_sigma).delete(api::slett_sigma))
        .route("/api/endringer", get(api::endringer))
        .route("/api/container", get(api::container).post(api::container_handling))
        .route("/api/bygg", post(api::bygg_svar))
        .route("/api/bevis", get(api::bevis))
        .route("/api/bevis/{fil}", get(api::bevis_fil))
        // Filene brukeren laster opp til samtalen. axum tar ellers ikke
        // imot mer enn 2 MB.
        .route("/api/opplast", post(api::opplast).layer(DefaultBodyLimit::max(innboks::MAKS_BYTES + 1024)))
        .route("/api/innboks", get(api::innboks))
        .route("/api/innboks/{id}", delete(api::slett_opplastet))
        .route("/api/innboks/{id}/sett-inn", post(api::sett_inn_opplastet))
        .route("/api/innboks/{id}/{fil}", get(api::opplastet_fil))
        .route("/intern/git-token", post(api::git_token))
        .route("/mcp", post(mcp::kall).get(mcp::ikke_stotte).delete(mcp::ikke_stotte))
        .route("/mcp/dok", post(mcp::kall_dok).get(mcp::ikke_stotte).delete(mcp::ikke_stotte))
        .route("/mcp/sigma", post(mcp::kall_sigma).get(mcp::ikke_stotte).delete(mcp::ikke_stotte))
        .route("/mcp/nettleser", post(mcp::kall_nettleser).get(mcp::ikke_stotte).delete(mcp::ikke_stotte))
        .route("/ide", any(proxy::ide))
        .route("/ide/", any(proxy::ide))
        .route("/ide/{*rest}", any(proxy::ide))
        .route("/web", any(proxy::web))
        .route("/web/", any(proxy::web))
        .route("/web/{*rest}", any(proxy::web))
        .nest_service("/flate", ServeDir::new(&app.o.flate))
        .route_service("/", ServeFile::new(app.o.flate.join("index.html")))
        .layer(middleware::from_fn_with_state(app.clone(), adgang))
        .with_state(app.clone());

    // Websiden til Prosjektet på sin egen port. Alt som kommer hit, går
    // til containeren til Prosjektet: ingenting av Ravnkodr nås her.
    let web_ruter = Router::new()
        .fallback(proxy::web_rot)
        .layer(middleware::from_fn_with_state(app.clone(), adgang_web))
        .with_state(app.clone());
    let web_adresse = SocketAddr::from(([0, 0, 0, 0], app.o.webport));
    let web_lytter = tokio::net::TcpListener::bind(web_adresse).await?;
    eprintln!("Websiden til Prosjektet ligger på {web_adresse}");
    tokio::spawn(async move {
        if let Err(e) = axum::serve(web_lytter, web_ruter.into_make_service_with_connect_info::<SocketAddr>()).await {
            eprintln!("Porten for websiden stoppet: {e}");
        }
    });

    let adresse = SocketAddr::from(([0, 0, 0, 0], app.o.port));
    let lytter = tokio::net::TcpListener::bind(adresse).await?;
    eprintln!("Ravnkodr lytter på {adresse}");
    axum::serve(lytter, ruter.into_make_service_with_connect_info::<SocketAddr>()).await?;
    Ok(())
}

/// Tailscale-brukeren i forespørselen, med små bokstaver. Tom når den mangler.
fn tailscale_bruker(foresporsel: &Request) -> String {
    foresporsel
        .headers()
        .get("tailscale-user-login")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_lowercase())
        .unwrap_or_default()
}

/// Hvem som slipper inn på porten for websiden: de samme brukerne som
/// i Ravnkodr. Her går alle stier til Prosjektet, så ingen sti er
/// unntatt, heller ikke `/healthz`.
async fn adgang_web(
    State(app): State<Arc<App>>,
    ConnectInfo(fra): ConnectInfo<SocketAddr>,
    foresporsel: Request,
    neste: Next,
) -> Response {
    if fra_webnettet(&app.o, fra.ip()) {
        return (StatusCode::FORBIDDEN, "Ravnkodr tar ikke imot kall fra containerne til Prosjektene.\n").into_response();
    }
    if !fra.ip().is_loopback() && !app.o.brukere.is_empty() && !app.o.brukere.contains(&tailscale_bruker(&foresporsel)) {
        return (StatusCode::FORBIDDEN, "Ravnkodr er ikke åpen for denne brukeren.\n").into_response();
    }
    neste.run(foresporsel).await
}

/// Hvem som slipper inn.
///
/// - Containerne til Prosjektene slipper ikke inn. De står på nettet for
///   websidene, og derfra kunne de ellers ha kalt seg en bruker.
/// - `/intern/` og `/mcp` er bare for prosessene i containeren.
/// - Resten nås gjennom Tailscale Serve, som fører opp hvem brukeren er.
///   Er `RAVNKODR_BRUKERE` satt, slipper bare de inn. Tailscale fjerner
///   overskriften fra det nettleseren sender, så den kan ikke settes
///   utenfra. Den som har skall på raven, kan sette den selv.
/// - Kall som endrer noe, og WebSocket, slipper ikke inn fra andre sider
///   enn Ravnkodr selv (se `opphav`). Det gjelder alle stier, også
///   `/intern/` og `/mcp`, som nettleseren til agentene ellers kunne nå.
async fn adgang(
    State(app): State<Arc<App>>,
    ConnectInfo(fra): ConnectInfo<SocketAddr>,
    foresporsel: Request,
    neste: Next,
) -> Response {
    let sti = foresporsel.uri().path();
    let lokal = fra.ip().is_loopback();
    if fra_webnettet(&app.o, fra.ip()) {
        return (StatusCode::FORBIDDEN, "Ravnkodr tar ikke imot kall fra containerne til Prosjektene.\n").into_response();
    }
    if opphav::fremmed(foresporsel.method(), foresporsel.headers()) {
        return (StatusCode::FORBIDDEN, "Ravnkodr tar ikke imot kall fra andre sider.\n").into_response();
    }
    if sti.starts_with("/intern/") || sti == "/mcp" || sti.starts_with("/mcp/") {
        if !lokal {
            return (StatusCode::FORBIDDEN, "Bare for prosessene i Ravnkodr.\n").into_response();
        }
    } else if sti != "/healthz" && !lokal && !app.o.brukere.is_empty() {
        if !app.o.brukere.contains(&tailscale_bruker(&foresporsel)) {
            return (StatusCode::FORBIDDEN, "Ravnkodr er ikke åpen for denne brukeren.\n").into_response();
        }
    }
    neste.run(foresporsel).await
}

/// Kommer kallet fra nettet for websidene?
fn fra_webnettet(o: &Oppsett, fra: IpAddr) -> bool {
    let (Some((egen, prefiks)), IpAddr::V4(fra)) = (o.webnett_adresse, fra.to_canonical()) else { return false };
    let maske = u32::MAX.checked_shl(32 - u32::from(prefiks.min(32))).unwrap_or(0);
    u32::from(egen) & maske == u32::from(fra) & maske
}

//! MCP-tjenerne til Ravnkodr.
//!
//! Zoo Code kan ikke gi en modus bare noen kommandoer i terminalen: en
//! modus har terminal eller ikke. Det som kan snevres inn per modus, er
//! MCP-tjenerne. Derfor er det fire, med hvert sitt sett verktøy:
//!
//! - `ravnkodr` (`/mcp`): `sjekk` og `bygg`. Verifiserer har ikke
//!   terminal, og kjører Prosjektets sjekk og bygger containeren her.
//!   `sjekk` måler også Docker før og etter: en sjekk som lar noe stå
//!   igjen, er rød. `bygg` venter på ja fra brukeren når Prosjektet er
//!   i drift.
//! - `ravnkodr-dok` (`/mcp/dok`): `lagre`. Arkitekt har ikke terminal,
//!   og lagrer planer og overleveringer hos GitHub her.
//! - `ravnkodr-sigma` (`/mcp/sigma`): `sigma`. Agentene som leser kode,
//!   skriver en Σ om et emne her når brukeren ber om det. Spør kan
//!   ikke skrive filer, men kan kalle et verktøy.
//! - `ravnkodr-nettleser` (`/mcp/nettleser`): `aapne`, `klikk`, `skriv`,
//!   `velg`, `se` og `bilde`. Agentene bruker websiden til Prosjektet
//!   slik et menneske gjør. Se `nettleser.rs`.
//!
//! Protokollen er MCP over HTTP (Streamable HTTP) uten strøm: hvert
//! kall er en POST med ett JSON-RPC-kall, og svaret er JSON.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use base64::Engine;
use serde_json::{json, Value};

use crate::{nettleser, prosjekt, sigma, App, Byggesporsmaal};

/// Hvor lenge sjekken får gå.
const FRIST_SEK: u64 = 900;
/// Hvor lenge `bygg` venter på ja fra brukeren når Prosjektet er i
/// drift. Zoo Code venter 1800 sekunder på verktøyet (`hugr::skriv_alt`),
/// og byggingen skal få plass etterpå.
pub const BYGG_SVARFRIST_SEK: u64 = 600;

pub async fn ikke_stotte() -> Response {
    (StatusCode::METHOD_NOT_ALLOWED, "Tjeneren svarer bare på POST.\n").into_response()
}

/// Verktøyene en MCP-tjener har.
#[derive(Clone, Copy, PartialEq)]
enum Sett {
    /// `ravnkodr`: sjekk og bygging.
    Drift,
    /// `ravnkodr-dok`: lagring av planer og overleveringer.
    Dok,
    /// `ravnkodr-sigma`: en Σ om et emne.
    Sigma,
    /// `ravnkodr-nettleser`: websiden til Prosjektet, brukt som et menneske.
    Nettleser,
}

impl Sett {
    fn navn(self) -> &'static str {
        match self {
            Sett::Drift => "ravnkodr",
            Sett::Dok => "ravnkodr-dok",
            Sett::Sigma => "ravnkodr-sigma",
            Sett::Nettleser => "ravnkodr-nettleser",
        }
    }
}

/// Det en MCP-tjener gir en agent, slik det står i Innstillinger.
pub fn om(tjener: &str) -> String {
    match tjener {
        "ravnkodr" => "kjører sjekken og bygger containeren".to_string(),
        "ravnkodr-dok" => "lagrer planer og overleveringer hos GitHub".to_string(),
        "ravnkodr-sigma" => "skriver en Σ om et emne".to_string(),
        "ravnkodr-nettleser" => "bruker websiden til Prosjektet i en nettleser".to_string(),
        annet => format!("verktøyene fra {annet}"),
    }
}

pub async fn kall(State(app): State<Arc<App>>, Json(k): Json<Value>) -> Response {
    svar(app, k, Sett::Drift).await
}

pub async fn kall_dok(State(app): State<Arc<App>>, Json(k): Json<Value>) -> Response {
    svar(app, k, Sett::Dok).await
}

pub async fn kall_sigma(State(app): State<Arc<App>>, Json(k): Json<Value>) -> Response {
    svar(app, k, Sett::Sigma).await
}

pub async fn kall_nettleser(State(app): State<Arc<App>>, Json(k): Json<Value>) -> Response {
    svar(app, k, Sett::Nettleser).await
}

fn verktoy(sett: Sett) -> Value {
    let ingen = json!({ "type": "object", "properties": {}, "additionalProperties": false });
    match sett {
        Sett::Drift => json!([{
            "name": "sjekk",
            "description": "Kjører sjekken til Prosjektet som er åpent (sjekk.sh i roten av repoet) og svarer med om den var grønn, og det den skrev. Måler Docker før og etter: står det igjen containere, nett eller volumer etter sjekken, er den rød. Svaret sier også om Prosjektet er i drift.",
            "inputSchema": ingen,
        }, {
            "name": "bygg",
            "description": "Bygger og starter containeren til Prosjektet som er åpent (docker compose up -d --build i roten av repoet), og svarer med om det gikk, og det Docker skrev. Den nye containeren erstatter den som kjørte. Er Prosjektet i drift, er dette å sette endringen i drift: da spør Ravnkodr brukeren i stripen og venter på svaret i opptil ti minutter. Uten ja bygges ingenting.",
            "inputSchema": ingen,
        }]),
        Sett::Dok => json!([{
            "name": "lagre",
            "description": "Lagrer en plan eller en overlevering hos GitHub: committer og pusher fila, og ser etter at den er der. Fila må være skrevet først, og være en datert Markdown-fil i docs/planer-fremover/ eller handover/. Svarer med om den er lagret, og grunnen når den ikke er det.",
            "inputSchema": {
                "type": "object",
                "properties": { "fil": { "type": "string", "description": "Stien fra roten av repoet, for eksempel docs/planer-fremover/2026-12-06-innlogging.md" } },
                "required": ["fil"],
                "additionalProperties": false,
            },
        }]),
        Sett::Sigma => json!([{
            "name": "sigma",
            "description": "Lager en Σ (Sigma) om et emne i Prosjektet som er åpent, når brukeren har bedt om det, for eksempel «Lag en sigma for stacken vi bruker». Du gir tittelen og innholdet. Ravnkodr gir Σ-en nummer, skriver fila i docs/sigma-historikk/, committer og pusher den. Skriv ikke fila selv. Svarer med stien, og om Σ-en er hos GitHub.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tittel": { "type": "string", "description": "Kort og beskrivende for innholdet, for eksempel «Stacken i prosjektet». Uten ordet Sigma, uten nummer og uten dato." },
                    "innhold": { "type": "string", "description": "Innholdet i Markdown, på norsk. Begynn med en overskrift på nivå 2 (##). Ingen overskrift på nivå 1: tittelen settes inn av Ravnkodr." },
                },
                "required": ["tittel", "innhold"],
                "additionalProperties": false,
            },
        }]),
        Sett::Nettleser => {
            let nr = json!({ "type": "integer", "minimum": 1, "description": "Hvilket av dem, når flere passer. 1 er det første." });
            json!([{
                "name": "aapne",
                "description": "Åpner en side på websiden til Prosjektet som er åpent, i en nettleser Ravnkodr holder for deg, og svarer med innholdet slik en skjermleser ser det, og det siden har meldt av feil. Siden blir stående, så du kan klikke og skrive videre med de andre verktøyene. Virker når containeren er bygget og startet fra Ravnkodr.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "sti": { "type": "string", "description": "Stien fra roten av websiden, for eksempel «/» eller «/kontakter?vis=alle»." } },
                    "required": ["sti"],
                    "additionalProperties": false,
                },
            }, {
                "name": "klikk",
                "description": "Klikker på noe på siden som er åpen: en knapp, en lenke, en fane eller en avkrysning. Svarer med innholdet etterpå.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "paa": { "type": "string", "description": "Teksten eller navnet på det som skal klikkes, slik det står i innholdet, for eksempel «Lagre». Eller «css=» og en CSS-velger." },
                        "rolle": { "type": "string", "description": "Rollen, når flere ting heter det samme: button, link, tab, checkbox, radio eller menuitem." },
                        "nr": nr,
                    },
                    "required": ["paa"],
                    "additionalProperties": false,
                },
            }, {
                "name": "skriv",
                "description": "Skriver i et felt på siden som er åpen. Det som sto der, blir erstattet. Svarer med innholdet etterpå.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "felt": { "type": "string", "description": "Ledeteksten eller plassholderen til feltet, slik den står i innholdet. Eller «css=» og en CSS-velger." },
                        "tekst": { "type": "string" },
                        "send": { "type": "boolean", "description": "Trykk Enter etterpå." },
                        "nr": nr,
                    },
                    "required": ["felt", "tekst"],
                    "additionalProperties": false,
                },
            }, {
                "name": "velg",
                "description": "Velger en verdi i en nedtrekksliste på siden som er åpen. Svarer med innholdet etterpå.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "felt": { "type": "string", "description": "Ledeteksten til lista." },
                        "verdi": { "type": "string", "description": "Teksten på valget." },
                        "nr": nr,
                    },
                    "required": ["felt", "verdi"],
                    "additionalProperties": false,
                },
            }, {
                "name": "se",
                "description": "Leser siden som er åpen på nytt, uten å gjøre noe. Bruk den når siden endrer seg av seg selv.",
                "inputSchema": ingen,
            }, {
                "name": "bilde",
                "description": "Tar et bilde av siden som er åpen. Du får bildet, og det lagres som bevis brukeren ser i Ravnkodr. Ta et bilde av hvert resultat du melder.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "navn": { "type": "string", "description": "Hva bildet viser, med to til fem ord, for eksempel «kontakt lagret»." },
                        "hele": { "type": "boolean", "description": "Hele siden, ikke bare det som er synlig uten å rulle." },
                    },
                    "required": ["navn"],
                    "additionalProperties": false,
                },
            }])
        }
    }
}

async fn svar(app: Arc<App>, k: Value, sett: Sett) -> Response {
    let metode = k.get("method").and_then(Value::as_str).unwrap_or_default();
    // Et varsel har ingen id og skal ikke ha svar.
    let Some(id) = k.get("id").cloned() else { return StatusCode::ACCEPTED.into_response() };
    let tekstsvar = |(tekst, feilet): (String, bool)| Ok(json!({ "content": [{ "type": "text", "text": tekst }], "isError": feilet }));
    let resultat = match metode {
        "initialize" => Ok(json!({
            "protocolVersion": k.pointer("/params/protocolVersion").and_then(Value::as_str).unwrap_or("2025-03-26"),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": sett.navn(), "version": env!("CARGO_PKG_VERSION") },
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": verktoy(sett) })),
        "tools/call" => match (sett, k.pointer("/params/name").and_then(Value::as_str)) {
            (Sett::Drift, Some("sjekk")) => tekstsvar(sjekk(&app).await),
            (Sett::Drift, Some("bygg")) => tekstsvar(bygg(&app).await),
            (Sett::Dok, Some("lagre")) => tekstsvar(lagre(&app, k.pointer("/params/arguments/fil").and_then(Value::as_str).unwrap_or_default()).await),
            (Sett::Sigma, Some("sigma")) => {
                let felt = |navn: &str| k.pointer(&format!("/params/arguments/{navn}")).and_then(Value::as_str).unwrap_or_default().to_string();
                tekstsvar(sigma_om_emne(&app, felt("tittel"), felt("innhold")).await)
            }
            (Sett::Nettleser, Some(navn @ ("aapne" | "klikk" | "skriv" | "velg" | "se" | "bilde"))) => {
                let s = nettleser::verktoy(&app, navn, k.pointer("/params/arguments").unwrap_or(&Value::Null)).await;
                let mut innhold = vec![json!({ "type": "text", "text": s.tekst })];
                if let Some(b) = s.bilde {
                    innhold.push(json!({ "type": "image", "data": base64::engine::general_purpose::STANDARD.encode(b), "mimeType": "image/png" }));
                }
                Ok(json!({ "content": innhold, "isError": s.feilet }))
            }
            (_, annet) => Err((-32602, format!("Ukjent verktøy: {}", annet.unwrap_or("(mangler)")))),
        },
        _ => Err((-32601, format!("Ukjent metode: {metode}"))),
    };
    Json(match resultat {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
        Err((kode, melding)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": kode, "message": melding } }),
    })
    .into_response()
}

/// Lagrer en plan eller en overlevering hos GitHub. Svarer med teksten
/// til agenten, og om det feilet. Σ-ene skriver og lagrer Ravnkodr selv.
pub async fn lagre(app: &Arc<App>, fil: &str) -> (String, bool) {
    let sti = fil.trim().trim_start_matches("./").trim_start_matches('/').to_string();
    match sigma::del(&sti) {
        Some((sigma::Slag::Plan | sigma::Slag::Overlevering, _)) => {}
        _ => {
            return (
                format!("«{fil}» kan ikke lagres med dette verktøyet. Det lagrer daterte Markdown-filer (ÅÅÅÅ-MM-DD-<navn>.md) i docs/planer-fremover/ og handover/, med stien fra roten av repoet."),
                true,
            )
        }
    }
    // Lagringen går ferdig også om agenten slutter å vente på svaret.
    let (a, s) = (app.clone(), sti.clone());
    match tokio::spawn(async move { sigma::lagre(&a, &s).await }).await {
        Ok(Ok(())) => (format!("{sti} er lagret hos GitHub."), false),
        Ok(Err(e)) => (format!("{sti} er ikke lagret hos GitHub: {e}"), true),
        Err(e) => (format!("Lagringen stoppet uventet: {e}"), true),
    }
}

/// Skriver en Σ om et emne og lagrer den hos GitHub. Svarer med teksten
/// til agenten, og om det feilet.
pub async fn sigma_om_emne(app: &Arc<App>, tittel: String, innhold: String) -> (String, bool) {
    // Skrivingen går ferdig også om agenten slutter å vente på svaret.
    let a = app.clone();
    match tokio::spawn(async move { sigma::skriv_emne(&a, &tittel, &innhold).await }).await {
        Ok(Ok((sti, Ok(())))) => (format!("Σ-en er skrevet og lagret hos GitHub: {sti}"), false),
        // Fila finnes. Et kall til ville gitt en Σ til, med nytt nummer.
        Ok(Ok((sti, Err(e)))) => (
            format!("Σ-en er skrevet til {sti}, men er ikke hos GitHub: {e}. Kall ikke verktøyet en gang til: fila finnes. Si til brukeren at den kan lagres fra Σ-inn i Ravnkodr, der den er merket «ikke hos GitHub»."),
            true,
        ),
        Ok(Err(e)) => (format!("Σ-en er ikke skrevet. {e}"), true),
        Err(e) => (format!("Skrivingen stoppet uventet: {e}"), true),
    }
}

/// Det som finnes i Docker: containere, nett og volumer, med en
/// beskrivelse av hver.
#[derive(Default)]
struct Docker {
    alt: BTreeMap<String, String>,
}

/// Måler Docker. Det som hører til andre arbeidskopier i `~/dev`, og
/// til Prosjektets eget Compose-prosjekt, telles ikke: det første er
/// andres, og det andre styres med `bygg` og «Stopp».
async fn docker_naa(app: &App, mappe: &Path, eget: Option<&str>) -> Option<Docker> {
    let rot = Path::new("/");
    let c = prosjekt::kjor("docker", &["ps", "-a", "--no-trunc", "--format", "{{.ID}}\t{{.Names}}\t{{.Image}}\t{{.Label \"com.docker.compose.project\"}}\t{{.Label \"com.docker.compose.project.working_dir\"}}"], rot, 30).await.ok()?;
    let n = prosjekt::kjor("docker", &["network", "ls", "--no-trunc", "--format", "{{.ID}}\t{{.Name}}\t{{.Label \"com.docker.compose.project\"}}"], rot, 30).await.ok()?;
    let v = prosjekt::kjor("docker", &["volume", "ls", "--format", "{{.Name}}\t{{.Label \"com.docker.compose.project\"}}"], rot, 30).await.ok()?;
    let mut andres: BTreeSet<String> = eget.map(str::to_string).into_iter().collect();
    for linje in c.lines() {
        let f: Vec<&str> = linje.split('\t').collect();
        let (prosjekt, wd) = (f.get(3).copied().unwrap_or(""), f.get(4).copied().unwrap_or(""));
        if !prosjekt.is_empty() && !wd.is_empty() && Path::new(wd).starts_with(&app.o.dev) && !Path::new(wd).starts_with(mappe) {
            andres.insert(prosjekt.to_string());
        }
    }
    let mut d = Docker::default();
    for linje in c.lines() {
        let f: Vec<&str> = linje.split('\t').collect();
        // Et image bygget av Compose har også etiketten med prosjektet,
        // og en container startet av det med `docker run`, arver den.
        // Bare en container med arbeidsmappen er startet av Compose.
        let startet_av_compose = !f.get(4).copied().unwrap_or("").is_empty();
        let prosjekt = if startet_av_compose { f.get(3).copied().unwrap_or("") } else { "" };
        if f.len() >= 3 && !andres.contains(prosjekt) {
            d.alt.insert(format!("c:{}", f[0]), format!("containeren {} (image {})", f[1], f[2]));
        }
    }
    for linje in n.lines() {
        let f: Vec<&str> = linje.split('\t').collect();
        if f.len() >= 2 && !andres.contains(f.get(2).copied().unwrap_or("")) {
            d.alt.insert(format!("n:{}", f[0]), format!("nettet {}", f[1]));
        }
    }
    for linje in v.lines() {
        let f: Vec<&str> = linje.split('\t').collect();
        if !f[0].is_empty() && !andres.contains(f.get(1).copied().unwrap_or("")) {
            d.alt.insert(format!("v:{}", f[0]), format!("volumet {}", f[0]));
        }
    }
    Some(d)
}

/// Det som er kommet til i Docker siden målingen `for_`.
async fn staar_igjen(app: &App, mappe: &Path, eget: Option<&str>, for_: &Docker) -> Vec<String> {
    let mut nytt = Vec::new();
    // En container startet med `--rm` blir borte et øyeblikk etter at
    // den stoppet. Det måles derfor en gang til før noe meldes.
    for runde in 0..2 {
        let Some(etter) = docker_naa(app, mappe, eget).await else { return Vec::new() };
        nytt = etter.alt.iter().filter(|(k, _)| !for_.alt.contains_key(*k)).map(|(_, v)| v.clone()).collect();
        if nytt.is_empty() || runde == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_secs(4)).await;
    }
    nytt
}

/// Kjører `sjekk.sh` i Prosjektet som er åpent. Svarer med teksten til
/// agenten, og om sjekken feilet.
///
/// Sjekken er rød også når prøvene gikk, men noe står igjen i Docker
/// etterpå. Agentene meldte «ingenting sto igjen» uten å ha sett etter
/// (8.12.2026, `postgres`: ett volum per kjøring). Nå måles det.
pub async fn sjekk(app: &App) -> (String, bool) {
    let (repo, i_drift) = {
        let t = app.t.lock().await;
        (t.aapent.clone(), t.kjorte_ved_aapning)
    };
    let Some(repo) = repo else {
        return ("Ingen Prosjekt er åpent.".into(), true);
    };
    let mappe = prosjekt::mappe(app, &repo);
    if !mappe.join("sjekk.sh").is_file() {
        return (
            format!(
                "Prosjektet {repo} har ingen sjekk.sh i roten av repoet, så dette verktøyet kan ikke kjøre sjekken. Sjekken må kjøres i terminalen av Koder eller Feilsøker, med kommandoene for bygging og prøver som står i AGENTS.md eller README.md i Prosjektet."
            ),
            true,
        );
    }
    let eget = prosjekt::compose_navn(&mappe).await;
    let for_ = docker_naa(app, &mappe, eget.as_deref()).await;
    // Exit-koden står sist i svaret: den er det som avgjør, ikke teksten.
    let kommando = "bash sjekk.sh 2>&1; kode=$?; echo \"Exit-kode: $kode\"; exit $kode";
    let svar = prosjekt::kjor("bash", &["-c", kommando], &mappe, FRIST_SEK).await;
    let igjen = match &for_ {
        Some(for_) => staar_igjen(app, &mappe, eget.as_deref(), for_).await,
        None => Vec::new(),
    };
    let mut hale = String::new();
    if for_.is_none() {
        hale.push_str("\n\nDocker lot seg ikke måle, så det er ikke kontrollert om sjekken lot noe stå igjen.");
    }
    if !igjen.is_empty() {
        hale.push_str(&format!(
            "\n\nSjekken lot dette stå igjen i Docker:\n{}\nEn sjekk skal rydde etter seg, også når den feiler: rett sjekk.sh (for eksempel med trap, og docker rm -fv for containere med volumer), og fjern det som står igjen. Hører noe av det ikke til sjekken, si hvilket.",
            igjen.iter().map(|i| format!("- {i}\n")).collect::<String>()
        ));
    }
    if i_drift {
        hale.push_str("\n\nProsjektet er i drift: containeren kjørte da Prosjektet ble åpnet. Verktøyet bygg spør brukeren før det setter noe i drift.");
    }
    match svar {
        Ok(ut) if igjen.is_empty() => (format!("Sjekken er grønn.\n\n{}{hale}", prosjekt::hale(&ut, 60)), false),
        Ok(ut) => (format!("Sjekken er rød: prøvene gikk, men sjekken ryddet ikke etter seg.\n\n{}{hale}", prosjekt::hale(&ut, 30)), true),
        Err(ut) => (format!("Sjekken feilet.\n\n{}{hale}", prosjekt::hale(&ut, 150)), true),
    }
}

/// Venter på at brukeren svarer i stripen. `None`: ikke noe svar i tide.
async fn spor_om_bygg(app: &App, repo: &str) -> Option<bool> {
    let nr = {
        let mut t = app.t.lock().await;
        t.bygg_nr += 1;
        t.bygg_spurt = Some(Byggesporsmaal { nr: t.bygg_nr, spurt: Instant::now(), svar: None });
        t.bygg_nr
    };
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let mut t = app.t.lock().await;
        // Et annet Prosjekt er åpnet, eller et nyere spørsmål er stilt.
        if t.aapent.as_deref() != Some(repo) || t.bygg_spurt.as_ref().map(|s| s.nr) != Some(nr) {
            return Some(false);
        }
        let (svar, spurt) = t.bygg_spurt.as_ref().map(|s| (s.svar, s.spurt))?;
        if svar.is_some() || spurt.elapsed() >= Duration::from_secs(BYGG_SVARFRIST_SEK) {
            t.bygg_spurt = None;
            return svar;
        }
    }
}

/// Bygger og starter containeren til Prosjektet som er åpent. Svarer
/// med teksten til agenten, og om det feilet.
///
/// Er Prosjektet i drift, er en bygging en dør som bare går én vei:
/// brukerne får den nye utgaven med en gang. Da bygges det bare når
/// brukeren har sagt ja i stripen.
pub async fn bygg(app: &Arc<App>) -> (String, bool) {
    let (repo, i_drift) = {
        let t = app.t.lock().await;
        (t.aapent.clone(), t.kjorte_ved_aapning)
    };
    let Some(repo) = repo else {
        return ("Ingen Prosjekt er åpent.".into(), true);
    };
    // Ravnkodr selv: svar nei med en gang, uten å spørre brukeren om noe
    // som likevel ikke kan gjøres herfra.
    if prosjekt::er_ravnkodr(app, &prosjekt::mappe(app, &repo)) {
        return (
            format!("Ikke bygget. {} Prøv ikke igjen, og bygg ikke i terminalen. Si i rapporten at koden er pushet, og at brukeren må bygge fra raven.", prosjekt::IKKE_SELV),
            true,
        );
    }
    if i_drift {
        match spor_om_bygg(app, &repo).await {
            Some(true) => {}
            Some(false) => {
                return (
                    "Ikke bygget: brukeren sa nei til å sette endringen i drift. Prøv ikke igjen, og bygg ikke i terminalen. Si i rapporten at endringen er committet, men ikke i drift.".into(),
                    true,
                )
            }
            None => {
                return (
                    format!(
                        "Ikke bygget: Prosjektet er i drift, og brukeren svarte ikke på {} minutter. Prøv ikke igjen, og bygg ikke i terminalen. Si i rapporten at dette står igjen til brukeren: trykk «I drift» i stripen i Ravnkodr, og så «Bygg og sett i drift».",
                        BYGG_SVARFRIST_SEK / 60
                    ),
                    true,
                )
            }
        }
    }
    // Byggingen går ferdig også om agenten slutter å vente på svaret.
    let a = app.clone();
    match tokio::spawn(async move { prosjekt::bygg_og_start(&a, &repo).await }).await {
        Ok(Ok(ut)) => (format!("Containeren er bygget og startet.\n\n{ut}"), false),
        Ok(Err(ut)) => (format!("Containeren lot seg ikke bygge og starte.\n\n{ut}"), true),
        Err(e) => (format!("Byggingen stoppet uventet: {e}"), true),
    }
}

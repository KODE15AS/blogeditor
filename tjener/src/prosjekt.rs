//! Prosjektene: åpne, lukke, lage og slette, og containeren til hvert.
//!
//! Et Prosjekt er ett repo hos GitHub, i en Prosjektgruppe (se
//! `github.rs`), med arbeidskopien i `~/dev/<mappe>`. Det er den samme
//! arbeidskopien Cursor bruker (norm «cursor»).
//!
//! Å åpne et Prosjekt peker editoren og samtalen på arbeidskopien. Det
//! starter og stopper ingenting som kjørte fra før. Regelen for
//! containeren:
//!
//! - **Det som kjørte da Prosjektet ble åpnet, er i drift.** Ravnkodr
//!   stopper det aldri av seg selv.
//! - **Det som startes mens Prosjektet er åpent, stoppes når det
//!   forlates,** og startes igjen neste gang Prosjektet åpnes. Da står
//!   bare det Prosjektet som er åpent, og går.
//! - **En ny bygging erstatter den forrige,** og det gamle imaget fjernes.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{hugr, innstillinger, App, Container, Hvem, Web};

/// Et reponavn slik GitHub tillater det. Gjelder Prosjekter som finnes.
pub fn gyldig_navn(navn: &str) -> bool {
    !navn.is_empty()
        && navn.len() <= 100
        && !navn.starts_with('.')
        && navn.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Navnet på et nytt Prosjekt: små bokstaver, tall og bindestrek. Det
/// samme navnet brukes i GitHub, `~/dev`, Docker og URL.
pub fn gyldig_nytt_navn(navn: &str) -> bool {
    navn.len() >= 2
        && navn.len() <= 60
        && navn.split('-').all(|del| !del.is_empty() && del.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

/// Arbeidskopien: `~/dev/<mappe>`. Mappen heter som regel det samme som
/// repoet, men ikke alltid (`mariadb` er `KODE15AS/MariaDB`).
pub fn mappe(app: &App, mappenavn: &str) -> PathBuf {
    app.o.dev.join(mappenavn)
}

/// Er mappen arbeidskopien til Ravnkodr selv? Ravnkodr kan ikke bygge,
/// stoppe eller fjerne containeren den selv kjører i.
pub fn er_ravnkodr(app: &App, m: &Path) -> bool {
    app.o.data.parent() == Some(m)
}

pub const IKKE_SELV: &str = "Dette er Ravnkodr selv. Den kan ikke bygge eller stoppe containeren den kjører i. Gjør det fra raven: docker compose up -d --build i ~/dev/ravnkodr.";

pub fn compose_fil(mappe: &Path) -> Option<PathBuf> {
    ["compose.yaml", "compose.yml", "docker-compose.yaml", "docker-compose.yml"].iter().map(|n| mappe.join(n)).find(|s| s.is_file())
}

/// Det Ravnkodr husker fra gang til gang.
#[derive(Default, Serialize, Deserialize)]
pub struct Lagret {
    /// Mappen i `~/dev` til Prosjektet som er åpent.
    pub aapent: Option<String>,
    #[serde(default)]
    pub hvem: Option<Hvem>,
    #[serde(default)]
    pub agent: String,
    #[serde(default)]
    pub kjorte_ved_aapning: bool,
    #[serde(default)]
    pub behold: bool,
    #[serde(default)]
    pub stoppet_her: Vec<String>,
    #[serde(default)]
    pub sist_gruppe: String,
}

pub fn les_tilstand(data: &Path) -> Lagret {
    std::fs::read_to_string(data.join("tilstand.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub async fn lagre_tilstand(app: &App) {
    let lagret = {
        let t = app.t.lock().await;
        Lagret {
            aapent: t.aapent.clone(),
            hvem: t.hvem.clone(),
            agent: t.agent.clone(),
            kjorte_ved_aapning: t.kjorte_ved_aapning,
            behold: t.behold,
            stoppet_her: t.stoppet_her.clone(),
            sist_gruppe: t.sist_gruppe.clone(),
        }
    };
    if let Ok(tekst) = serde_json::to_string_pretty(&lagret) {
        let _ = std::fs::write(app.o.data.join("tilstand.json"), tekst + "\n");
    }
}

/// Kjører et program og gir det som ble skrevet. Feiler programmet, er
/// feilen det som ble skrevet.
pub async fn kjor(program: &str, argumenter: &[&str], mappe: &Path, sekunder: u64) -> Result<String, String> {
    let barn = tokio::process::Command::new(program)
        .args(argumenter)
        .current_dir(mappe)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let ut = match tokio::time::timeout(Duration::from_secs(sekunder), barn).await {
        Err(_) => return Err(format!("{program} {} ble ikke ferdig på {sekunder} sekunder", argumenter.first().unwrap_or(&""))),
        Ok(Err(e)) => return Err(format!("{program} lot seg ikke starte: {e}")),
        Ok(Ok(ut)) => ut,
    };
    let mut tekst = String::from_utf8_lossy(&ut.stdout).to_string();
    let feil = String::from_utf8_lossy(&ut.stderr);
    if !feil.trim().is_empty() {
        if !tekst.is_empty() && !tekst.ends_with('\n') {
            tekst.push('\n');
        }
        tekst.push_str(&feil);
    }
    if ut.status.success() {
        Ok(tekst)
    } else {
        Err(if tekst.trim().is_empty() { format!("{program} avsluttet med {}", ut.status) } else { tekst })
    }
}

/// De siste linjene av en tekst.
pub fn hale(tekst: &str, linjer: usize) -> String {
    let alle: Vec<&str> = tekst.trim_end().lines().collect();
    alle[alle.len().saturating_sub(linjer)..].join("\n")
}

// ---------------------------------------------------------------
// Arbeidskopiene i ~/dev
// ---------------------------------------------------------------

/// `eier/repo` hos GitHub, med små bokstaver, lest ut av en adresse som
/// `git@github-kode15:KODE15AS/web-gateway.git`.
fn github_navn(adresse: &str) -> Option<String> {
    if !adresse.to_lowercase().contains("github") {
        return None;
    }
    let s = adresse.trim().trim_end_matches('/');
    let s = s.strip_suffix(".git").unwrap_or(s);
    let (foran, repo) = s.rsplit_once('/')?;
    let eier = foran.rsplit([':', '/']).next()?;
    (!eier.is_empty() && !repo.is_empty()).then(|| format!("{eier}/{repo}").to_lowercase())
}

/// Hvilket repo hos GitHub mappen er arbeidskopien til. Leses rett fra
/// `.git/config`, så hele `~/dev` kan gås gjennom uten å starte git.
fn origin(m: &Path) -> Option<String> {
    let tekst = std::fs::read_to_string(m.join(".git/config")).ok()?;
    let mut i_origin = false;
    for linje in tekst.lines() {
        let l = linje.trim();
        if l.starts_with('[') {
            i_origin = l.replace(' ', "") == "[remote\"origin\"]";
        } else if i_origin {
            if let Some((nokkel, verdi)) = l.split_once('=') {
                if nokkel.trim() == "url" {
                    return github_navn(verdi);
                }
            }
        }
    }
    None
}

/// Arbeidskopiene i `~/dev`: `eier/repo` med små bokstaver, og mappen.
/// Et repo kjennes igjen på adressen til `origin`, ikke på mappenavnet.
pub fn arbeidskopier(dev: &Path) -> HashMap<String, String> {
    let mut navn: Vec<String> = std::fs::read_dir(dev).map(|p| p.flatten().map(|p| p.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
    navn.sort();
    let mut ut = HashMap::new();
    for n in navn {
        if let Some(repo) = origin(&dev.join(&n)) {
            ut.entry(repo).or_insert(n);
        }
    }
    ut
}

fn nokkel(gruppe: &str, repo: &str) -> String {
    format!("{gruppe}/{repo}").to_lowercase()
}

/// Hvilket repo mappen hører til, for en tilstand som er lagret av en
/// eldre utgave av Ravnkodr.
pub fn hvem_for_mappe(app: &App, mappenavn: &str) -> Option<Hvem> {
    let n = origin(&mappe(app, mappenavn))?;
    let (gruppe, repo) = n.split_once('/')?;
    Some(Hvem { gruppe: gruppe.to_string(), repo: repo.to_string() })
}

/// Adressen arbeidskopien får som `origin`. Det er SSH-adressen norm
/// «cursor» bruker, så den samme arbeidskopien virker i Cursor. Git i
/// Ravnkodr skriver den om til HTTPS med token (se `hugr::git_oppsett`).
fn adresse(app: &App, gruppe: &str, repo: &str) -> String {
    format!("git@{}:{gruppe}/{repo}.git", app.o.git_alias)
}

// ---------------------------------------------------------------
// Containerne
// ---------------------------------------------------------------

/// Mappene Compose-prosjektene som kjører nå, er startet fra.
pub async fn mapper_som_kjorer() -> Vec<PathBuf> {
    kjor("docker", &["ps", "--format", "{{.Label \"com.docker.compose.project.working_dir\"}}"], Path::new("/"), 20)
        .await
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| PathBuf::from(l.trim()))
        .collect()
}

/// Containerne som er startet fra mappen eller en undermappe: hvor
/// mange som kjører, hvor mange som finnes, og Compose-prosjektene.
async fn containere(m: &Path) -> (usize, usize, Vec<String>) {
    let format = "{{.State}}\t{{.Label \"com.docker.compose.project\"}}\t{{.Label \"com.docker.compose.project.working_dir\"}}";
    let ut = kjor("docker", &["ps", "-a", "--format", format], Path::new("/"), 20).await.unwrap_or_default();
    let (mut kjorer, mut finnes, mut prosjekter) = (0, 0, Vec::new());
    for linje in ut.lines() {
        let mut felt = linje.split('\t');
        let (tilstand, prosjekt, wd) = (felt.next().unwrap_or(""), felt.next().unwrap_or(""), felt.next().unwrap_or(""));
        if wd.is_empty() || !Path::new(wd).starts_with(m) {
            continue;
        }
        finnes += 1;
        if tilstand == "running" {
            kjorer += 1;
        }
        if !prosjekt.is_empty() && !prosjekter.iter().any(|p| p == prosjekt) {
            prosjekter.push(prosjekt.to_string());
        }
    }
    (kjorer, finnes, prosjekter)
}

/// Navnet Compose gir prosjektet i mappen.
pub async fn compose_navn(m: &Path) -> Option<String> {
    let tekst = kjor("docker", &["compose", "config", "--format", "json"], m, 30).await.ok()?;
    let v: serde_json::Value = serde_json::from_str(&tekst).ok()?;
    v.get("name")?.as_str().map(str::to_string)
}

/// Leser hva containeren til Prosjektet gjør akkurat nå.
pub async fn les_container(app: &App, mappenavn: &str) {
    let m = mappe(app, mappenavn);
    let compose = compose_fil(&m).is_some();
    let (kjorer, finnes, _) = containere(&m).await;
    let tilstand = if kjorer > 0 {
        "kjorer"
    } else if finnes > 0 {
        "stoppet"
    } else {
        "ingen"
    };
    // Websiden vises under /web/ bare for det som er startet herfra.
    // Det som er i drift, kobles ikke på noe nett: det skal stå urørt.
    let i_drift = {
        let t = app.t.lock().await;
        if t.aapent.as_deref() != Some(mappenavn) {
            return;
        }
        t.kjorte_ved_aapning
    };
    // Websiden følger containeren, ikke det stripen kaller tilstanden:
    // etter en bygging som feilet, kjører den forrige containeren videre.
    let web = if i_drift || kjorer == 0 { None } else { finn_web(app, &m).await };
    let mut t = app.t.lock().await;
    if t.aapent.as_deref() != Some(mappenavn) {
        return;
    }
    if !["bygger", "feilet"].contains(&t.container.tilstand.as_str()) {
        t.container.tilstand = tilstand.to_string();
    }
    t.container.compose = compose;
    t.container.antall = kjorer;
    t.web = web;
}

/// Adressen og prefikset Ravnkodr har på nettet for websidene. `None`
/// når tjeneren kjører utenfor Docker, eller ikke står på nettet.
pub async fn egen_adresse(container: &str, nett: &str) -> Option<(std::net::Ipv4Addr, u8)> {
    if container.is_empty() {
        return None;
    }
    let tekst = kjor("docker", &["inspect", "--type", "container", container], Path::new("/"), 10).await.ok()?;
    let alle: Vec<serde_json::Value> = serde_json::from_str(&tekst).ok()?;
    let n = &alle.first()?["NetworkSettings"]["Networks"][nett];
    Some((n["IPAddress"].as_str()?.parse().ok()?, u8::try_from(n["IPPrefixLen"].as_u64()?).ok()?))
}

/// Finner websiden til Prosjektet, og kobler containeren på nettet for
/// websidene.
///
/// Hvert Prosjekt har sitt eget Docker-nett, og Docker slipper ikke
/// trafikk mellom nettene. Ravnkodr har derfor ett nett for websidene
/// (`ravnkodr_web` i compose.yaml), og containeren til Prosjektet som
/// er åpent, kobles på det. Da trenger ikke Prosjektet å åpne noen port
/// på raven. Nettet er internt: det gir ingen vei ut.
///
/// Ravnkodr kobles aldri på nettet til et Prosjekt. Da flytter Docker
/// den publiserte porten til Ravnkodr over på det nettet, og alle åpne
/// forbindelser brytes når nettet kobles av igjen.
///
/// Containeren er den som heter det samme som Prosjektet (norm
/// «container»), ellers den første. Porten er den laveste containeren
/// oppgir (`EXPOSE`), eller den som står i etiketten
/// `ravnkodr.web.port`.
async fn finn_web(app: &App, m: &Path) -> Option<Web> {
    app.o.webnett_adresse?;
    compose_fil(m)?;
    let ider = kjor("docker", &["compose", "ps", "--status", "running", "-q"], m, 20).await.ok()?;
    let ider: Vec<&str> = ider.split_whitespace().collect();
    if ider.is_empty() {
        return None;
    }
    let mut argumenter = vec!["inspect"];
    argumenter.extend(&ider);
    let tekst = kjor("docker", &argumenter, m, 20).await.ok()?;
    let alle: Vec<serde_json::Value> = serde_json::from_str(&tekst).ok()?;
    let navn = m.file_name()?.to_string_lossy().to_string();
    let c = alle.iter().find(|c| c["Name"].as_str().is_some_and(|n| n.trim_start_matches('/').eq_ignore_ascii_case(&navn))).or(alle.first())?;
    let port: u16 = match c["Config"]["Labels"]["ravnkodr.web.port"].as_str() {
        Some(p) => p.trim().parse().ok()?,
        None => c["Config"]["ExposedPorts"].as_object()?.keys().filter_map(|k| k.strip_suffix("/tcp")?.parse().ok()).min()?,
    };
    let id = c["Id"].as_str()?.to_string();
    let paa_nettet = |c: &serde_json::Value| c["NetworkSettings"]["Networks"][&app.o.webnett]["IPAddress"].as_str().filter(|a| !a.is_empty()).map(str::to_string);
    let adresse = match paa_nettet(c) {
        Some(a) => a,
        None => {
            // Prioritet -1: Prosjektets eget nett er fortsatt veien ut.
            if let Err(e) = kjor("docker", &["network", "connect", "--gw-priority", "-1", &app.o.webnett, &id], m, 20).await {
                eprintln!("Fikk ikke {navn} på nettet {}: {}", app.o.webnett, hale(&e, 2));
                return None;
            }
            let tekst = kjor("docker", &["inspect", &id], m, 20).await.ok()?;
            let etter: Vec<serde_json::Value> = serde_json::from_str(&tekst).ok()?;
            paa_nettet(etter.first()?)?
        }
    };
    Some(Web { maal: format!("{adresse}:{port}"), container: id, start: c["State"]["StartedAt"].as_str().unwrap_or_default().to_string() })
}

/// Kobler containeren til Prosjektet av nettet for websidene.
async fn koble_fra(app: &App, mappenavn: &str) {
    let web = {
        let mut t = app.t.lock().await;
        if t.aapent.as_deref() != Some(mappenavn) {
            return;
        }
        t.web.take()
    };
    if let Some(web) = web {
        let _ = kjor("docker", &["network", "disconnect", &app.o.webnett, &web.container], Path::new("/"), 20).await;
    }
}

/// Bygger og starter containeren, og venter til det er gjort. Svaret
/// er det Docker skrev. En ny bygging erstatter den forrige.
pub async fn bygg_og_start(app: &Arc<App>, mappenavn: &str) -> Result<String, String> {
    let m = mappe(app, mappenavn);
    if er_ravnkodr(app, &m) {
        return Err(IKKE_SELV.into());
    }
    if compose_fil(&m).is_none() {
        return Err("Prosjektet har ingen Compose-fil i roten av repoet.".into());
    }
    // Compose kjenner et prosjekt på navnet, ikke på mappen. Kjører
    // det samme prosjektet fra en annen mappe, ville en start herfra
    // tatt over containerne der.
    let navn = compose_navn(&m).await;
    if let Some(navn) = &navn {
        let filter = format!("label=com.docker.compose.project={navn}");
        let fra = kjor("docker", &["ps", "--filter", &filter, "--format", "{{.Label \"com.docker.compose.project.working_dir\"}}"], &m, 20).await.unwrap_or_default();
        if let Some(annen) = fra.lines().map(str::trim).find(|l| !l.is_empty() && !Path::new(l).starts_with(&m)) {
            return Err(format!("Compose-prosjektet «{navn}» kjører allerede fra {annen}. Det startes og stoppes derfra, ikke fra {}.", m.display()));
        }
    }
    let (nr, startet_her) = {
        let mut t = app.t.lock().await;
        if t.aapent.as_deref() != Some(mappenavn) {
            return Err("Prosjektet er ikke åpent.".into());
        }
        t.start_nr += 1;
        t.container.tilstand = "bygger".into();
        t.container.melding.clear();
        (t.start_nr, !t.kjorte_ved_aapning)
    };
    let svar = kjor("docker", &["compose", "up", "-d", "--build"], &m, 1800).await;
    if svar.is_ok() {
        // Bare siste versjon står igjen: imaget den forrige ble bygget
        // til, har ikke lenger noe navn og fjernes.
        if let Some(navn) = &navn {
            let filter = format!("label=com.docker.compose.project={navn}");
            let _ = kjor("docker", &["image", "prune", "-f", "--filter", &filter], &m, 120).await;
        }
    }
    let forlatt = {
        let mut t = app.t.lock().await;
        if t.aapent.as_deref() != Some(mappenavn) {
            true
        } else {
            // En nyere start gjelder, og skriver tilstanden selv.
            if t.start_nr == nr {
                match &svar {
                    Ok(logg) => {
                        t.container.tilstand = "kjorer".into();
                        t.byggelogg = hale(logg, 200);
                    }
                    Err(logg) => {
                        t.container.tilstand = "feilet".into();
                        t.container.melding = format!("Containeren lot seg ikke starte: {}", hale(logg, 4));
                        t.byggelogg = hale(logg, 200);
                    }
                }
            }
            false
        }
    };
    if forlatt {
        // Prosjektet ble forlatt mens det bygget. Det som ble startet
        // herfra, skal ikke bli stående.
        if svar.is_ok() && startet_her {
            stopp_og_husk(app, mappenavn).await;
        }
    } else {
        // Websiden vises så snart containeren er oppe.
        les_container(app, mappenavn).await;
    }
    svar.map(|l| hale(&l, 60)).map_err(|l| hale(&l, 150))
}

/// Bygger og starter containeren i bakgrunnen. Stripen viser hvordan
/// det går.
pub async fn start_container(app: &Arc<App>, mappenavn: &str) {
    let m = mappe(app, mappenavn);
    let hinder = if er_ravnkodr(app, &m) {
        Some(IKKE_SELV)
    } else if compose_fil(&m).is_none() {
        Some("Prosjektet har ingen Compose-fil i roten av repoet.")
    } else {
        None
    };
    if let Some(hinder) = hinder {
        let mut t = app.t.lock().await;
        if t.aapent.as_deref() == Some(mappenavn) {
            t.container.melding = hinder.into();
        }
        return;
    }
    {
        // Stripen skal vise «bygger» med en gang, ikke først når
        // bakgrunnsjobben er kommet i gang.
        let mut t = app.t.lock().await;
        if t.aapent.as_deref() == Some(mappenavn) {
            t.container.tilstand = "bygger".into();
            t.container.melding.clear();
        }
    }
    let app = app.clone();
    let mappenavn = mappenavn.to_string();
    tokio::spawn(async move {
        if let Err(e) = bygg_og_start(&app, &mappenavn).await {
            let mut t = app.t.lock().await;
            if t.aapent.as_deref() == Some(mappenavn.as_str()) && t.container.tilstand == "bygger" {
                t.container.tilstand = "feilet".into();
                t.container.melding = hale(&e, 4);
            }
        }
    });
}

/// Stopper det som er startet herfra, og husker at det skal startes
/// igjen neste gang Prosjektet åpnes.
async fn stopp_og_husk(app: &App, mappenavn: &str) {
    let m = mappe(app, mappenavn);
    match kjor("docker", &["compose", "stop"], &m, 120).await {
        Ok(_) => {
            let mut t = app.t.lock().await;
            if !t.stoppet_her.iter().any(|s| s == mappenavn) {
                t.stoppet_her.push(mappenavn.to_string());
            }
        }
        Err(e) => eprintln!("Stoppet ikke containeren til {mappenavn}: {}", hale(&e, 3)),
    }
    lagre_tilstand(app).await;
}

/// Stopper containeren fordi brukeren ber om det. Den fjernes ikke:
/// neste start går fort. Den startes ikke av seg selv igjen.
pub async fn stopp_container(app: &App, mappenavn: &str) -> Result<()> {
    let m = mappe(app, mappenavn);
    if er_ravnkodr(app, &m) {
        bail!("{IKKE_SELV}");
    }
    if compose_fil(&m).is_none() {
        bail!("Prosjektet har ingen Compose-fil i roten av repoet. Stopp containerne fra terminalen.");
    }
    koble_fra(app, mappenavn).await;
    kjor("docker", &["compose", "stop"], &m, 120).await.map_err(|e| anyhow!("Containeren lot seg ikke stoppe: {}", hale(&e, 3)))?;
    {
        let mut t = app.t.lock().await;
        t.stoppet_her.retain(|s| s != mappenavn);
        if t.aapent.as_deref() == Some(mappenavn) {
            t.start_nr += 1;
            t.container.tilstand = "stoppet".into();
            t.container.melding.clear();
        }
    }
    lagre_tilstand(app).await;
    Ok(())
}

/// Skal containeren bli stående når Prosjektet forlates? Gjelder det
/// som er startet herfra. Det som var i drift, står uansett.
pub async fn sett_behold(app: &App, behold: bool) {
    app.t.lock().await.behold = behold;
    lagre_tilstand(app).await;
}

// ---------------------------------------------------------------
// Åpne og lukke
// ---------------------------------------------------------------

/// Avbryter samtalen som går. Den står i historikken og kan tas opp igjen.
pub async fn stopp_samtalen(app: &App) {
    hugr::kommando(app, json!({ "kommando": "stopp" }), Duration::from_secs(4)).await;
}

/// Forlater Prosjektet som er åpent: samtalen avbrytes, og containeren
/// settes tilbake slik den var da Prosjektet ble åpnet. Det som var i
/// drift, står. Det som er startet herfra, stoppes.
async fn forlat(app: &App) {
    let (mappenavn, stoppes) = {
        let t = app.t.lock().await;
        (t.aapent.clone(), !t.kjorte_ved_aapning && !t.behold)
    };
    let Some(mappenavn) = mappenavn else { return };
    // En samtale som fortsatt går, ville skrevet i lageret til det neste
    // Prosjektet: Zoo Code slår opp lageret hver gang den skriver.
    stopp_samtalen(app).await;
    // Nettleseren til agentene og et spørsmål om bygging gjelder
    // Prosjektet som forlates.
    crate::nettleser::lukk(app).await;
    app.t.lock().await.bygg_spurt = None;
    koble_fra(app, &mappenavn).await;
    let m = mappe(app, &mappenavn);
    if stoppes && compose_fil(&m).is_some() && containere(&m).await.0 > 0 {
        stopp_og_husk(app, &mappenavn).await;
    }
    app.t.lock().await.start_nr += 1;
}

/// Flytter samtalene fra der eldre utgaver av Ravnkodr la dem, i
/// `data/zoo/` i repoet, til lageret hos Ravnkodr.
pub fn flytt_samtalene(app: &App, mappenavn: &str) {
    let gammel = mappe(app, mappenavn).join("data/zoo");
    let ny = hugr::lager(app, Some(mappenavn));
    if gammel.join("tasks").is_dir() && !ny.exists() {
        if let Some(over) = ny.parent() {
            let _ = std::fs::create_dir_all(over);
        }
        if std::fs::rename(&gammel, &ny).is_ok() {
            // Mappen ble laget for samtalene. Er den tom nå, fjernes den.
            let _ = std::fs::remove_dir(mappe(app, mappenavn).join("data"));
        }
    }
}

/// Åpner et Prosjekt: editoren og samtalen pekes på arbeidskopien i
/// `~/dev`. Mangler den, klones repoet dit. Ingenting startes eller
/// stoppes, bortsett fra det Ravnkodr selv stoppet da Prosjektet sist
/// ble forlatt.
pub async fn aapne(app: &Arc<App>, gruppe: &str, repo: &str) -> Result<()> {
    if !gyldig_navn(repo) {
        bail!("«{repo}» er ikke et gyldig navn på et Prosjekt");
    }
    let gruppe = app.gh.gruppe(gruppe).await?.navn;
    let _en_om_gangen = app.bytte.lock().await;
    aapne_uten_laas(app, &gruppe, repo).await
}

async fn aapne_uten_laas(app: &Arc<App>, gruppe: &str, repo: &str) -> Result<()> {
    if app.t.lock().await.hvem.as_ref().is_some_and(|h| nokkel(&h.gruppe, &h.repo) == nokkel(gruppe, repo)) {
        return Ok(());
    }
    let kjent = arbeidskopier(&app.o.dev).remove(&nokkel(gruppe, repo));
    let mappenavn = kjent.clone().unwrap_or_else(|| repo.to_string());
    let m = mappe(app, &mappenavn);
    if kjent.is_none() && m.exists() {
        bail!(
            "~/dev/{mappenavn} finnes fra før og er ikke arbeidskopien til {gruppe}/{repo}. Flytt mappen eller gi den et annet navn, så kan Prosjektet klones."
        );
    }
    forlat(app).await;
    if kjent.is_none() {
        kjor("git", &["clone", &adresse(app, gruppe, repo), &mappenavn], &app.o.dev, 600).await.map_err(|e| anyhow!("Kloningen feilet: {}", hale(&e, 6)))?;
    }
    flytt_samtalene(app, &mappenavn);
    let (kjorer, _, _) = containere(&m).await;
    // Stripen laster editoren på nytt så snart den ser det nye
    // Prosjektet, og Zoo Code leser lageret for samtalene når vinduet
    // lastes. `skriv_alt` må derfor være ferdig like etter at tilstanden
    // er byttet. Modellista kan ta ti sekunder å hente, så den hentes
    // først. Uten dette havnet samtalen i lageret til forrige Prosjekt
    // (8.12.2026).
    innstillinger::modeller(app).await;
    let startes = {
        let mut t = app.t.lock().await;
        t.aapent = Some(mappenavn.clone());
        t.hvem = Some(Hvem { gruppe: gruppe.to_string(), repo: repo.to_string() });
        t.sist_gruppe = gruppe.to_string();
        t.container = Container::default();
        t.byggelogg.clear();
        t.web = None;
        t.bak = None;
        t.varsel.clear();
        t.kjorte_ved_aapning = kjorer > 0;
        t.behold = false;
        // Det Ravnkodr stoppet da Prosjektet sist ble forlatt, startes igjen.
        let stoppet_her = t.stoppet_her.iter().any(|s| *s == mappenavn);
        t.stoppet_her.retain(|s| *s != mappenavn);
        stoppet_her && kjorer == 0
    };
    lagre_tilstand(app).await;
    hugr::skriv_alt(app).await?;
    if startes {
        start_container(app, &mappenavn).await;
    }
    les_container(app, &mappenavn).await;
    se_etter_nytt(app, &mappenavn, repo);
    Ok(())
}

/// Henter fra GitHub i bakgrunnen og teller commitene arbeidskopien
/// mangler. Arbeidskopien endres ikke: i en Drengr i drift kan filene
/// være montert rett inn i tjenesten.
fn se_etter_nytt(app: &Arc<App>, mappenavn: &str, repo: &str) {
    let app = app.clone();
    let mappenavn = mappenavn.to_string();
    let repo = repo.to_lowercase();
    tokio::spawn(async move {
        let m = mappe(&app, &mappenavn);
        // Har Cadifai eller Studio en arbeidsflate for det samme repoet?
        let navn = kjor("docker", &["ps", "-a", "--format", "{{.Names}}"], Path::new("/"), 20).await.unwrap_or_default();
        let flate = navn.lines().find(|n| *n == format!("cdfy-ws-{repo}") || n.starts_with(&format!("k15s-ws-{repo}-"))).map(str::to_string);
        if let Some(flate) = flate {
            let hos = if flate.starts_with("cdfy-") { "Cadifai" } else { "Studio" };
            let mut t = app.t.lock().await;
            if t.aapent.as_deref() == Some(mappenavn.as_str()) {
                t.varsel = format!("Prosjektet har også en arbeidsflate hos {hos} ({flate}), som pusher fra sin egen arbeidskopi. Hent ofte, så dere ikke skriver over hverandre.");
            }
        }
        let bak = match kjor("git", &["fetch", "--quiet", "origin"], &m, 120).await {
            Ok(_) => kjor("git", &["rev-list", "--count", "HEAD..@{upstream}"], &m, 20).await.ok().and_then(|t| t.trim().parse().ok()),
            Err(_) => None,
        };
        let mut t = app.t.lock().await;
        if t.aapent.as_deref() == Some(mappenavn.as_str()) {
            t.bak = bak;
        }
    });
}

/// Henter det nye fra GitHub inn i arbeidskopien, når brukeren ber om det.
pub async fn hent(app: &Arc<App>) -> Result<String> {
    let (mappenavn, repo) = {
        let t = app.t.lock().await;
        (t.aapent.clone(), t.hvem.as_ref().map(|h| h.repo.clone()))
    };
    let (Some(mappenavn), Some(repo)) = (mappenavn, repo) else { bail!("Ingen Prosjekt er åpent.") };
    let m = mappe(app, &mappenavn);
    let ut = kjor("git", &["pull", "--ff-only"], &m, 180).await.map_err(|e| anyhow!("Hentet ikke fra GitHub: {}", hale(&e, 4)))?;
    app.t.lock().await.bak = Some(0);
    se_etter_nytt(app, &mappenavn, &repo);
    Ok(hale(&ut, 3))
}

/// Lukker Prosjektet som er åpent.
pub async fn lukk(app: &Arc<App>) -> Result<()> {
    let _en_om_gangen = app.bytte.lock().await;
    lukk_uten_laas(app).await
}

async fn lukk_uten_laas(app: &Arc<App>) -> Result<()> {
    if app.t.lock().await.aapent.is_none() {
        return Ok(());
    }
    forlat(app).await;
    // Som i `aapne_uten_laas`: modellista hentes før tilstanden byttes.
    innstillinger::modeller(app).await;
    {
        let mut t = app.t.lock().await;
        t.aapent = None;
        t.hvem = None;
        t.container = Container::default();
        t.byggelogg.clear();
        t.web = None;
        t.bak = None;
        t.varsel.clear();
        t.kjorte_ved_aapning = false;
        t.behold = false;
    }
    lagre_tilstand(app).await;
    hugr::skriv_alt(app).await
}

// ---------------------------------------------------------------
// Lenkene i README
// ---------------------------------------------------------------

#[derive(Serialize)]
pub struct Lenke {
    pub hva: String,
    pub tilgang: String,
    pub url: String,
}

/// Lenkene i tabellen under «Lenker» i README (norm «lenker»). De
/// vises til høyre for samtalen når Prosjektet er i drift.
pub fn lenker(m: &Path) -> Vec<Lenke> {
    let Ok(tekst) = std::fs::read_to_string(m.join("README.md")) else { return Vec::new() };
    let ren = |s: &str| s.replace("**", "").replace('`', "").trim().to_string();
    let mut ut = Vec::new();
    let mut i_lenker = false;
    for linje in tekst.lines() {
        let l = linje.trim();
        if l.starts_with('#') {
            if i_lenker {
                break;
            }
            i_lenker = l.trim_start_matches('#').trim().eq_ignore_ascii_case("lenker");
            continue;
        }
        if !i_lenker || !l.starts_with('|') {
            continue;
        }
        let felt: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
        if felt.len() < 3 || felt[0].eq_ignore_ascii_case("hva") || felt[0].starts_with("--") || felt[0].starts_with(":-") {
            continue;
        }
        let rest = felt[2..].join("|");
        let Some(start) = rest.find("http://").or_else(|| rest.find("https://")) else { continue };
        let url: String = rest[start..].chars().take_while(|c| !c.is_whitespace() && !matches!(c, ')' | '|' | '`' | '>' | '"' | ']')).collect();
        ut.push(Lenke { hva: ren(felt[0]), tilgang: ren(felt[1]), url });
        if ut.len() >= 12 {
            break;
        }
    }
    ut
}

// ---------------------------------------------------------------
// Nytt og slett
// ---------------------------------------------------------------

fn kopier_mal(fra: &Path, til: &Path, bytt: &[(&str, &str)]) -> Result<()> {
    std::fs::create_dir_all(til)?;
    for post in std::fs::read_dir(fra)? {
        let post = post?;
        let maal = til.join(post.file_name());
        if post.file_type()?.is_dir() {
            kopier_mal(&post.path(), &maal, bytt)?;
            continue;
        }
        match std::fs::read_to_string(post.path()) {
            Ok(mut tekst) => {
                // I HTML skal det brukeren skrev, stå som tekst.
                let html = post.path().extension().is_some_and(|e| e == "html");
                for (merke, verdi) in bytt {
                    let verdi = if html { verdi.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") } else { verdi.to_string() };
                    tekst = tekst.replace(merke, &verdi);
                }
                std::fs::write(&maal, tekst)?;
            }
            // Ikke tekst: kopieres som den er.
            Err(_) => {
                std::fs::copy(post.path(), &maal)?;
            }
        }
        std::fs::set_permissions(&maal, post.metadata()?.permissions())?;
    }
    Ok(())
}

/// Lager et nytt Prosjekt fra malen: repo i gruppen, arbeidskopi i
/// `~/dev` og første commit. Det åpnes etterpå, og containeren bygges
/// og startes denne ene gangen, så startsiden står til høyre.
pub async fn nytt(app: &Arc<App>, gruppe: &str, navn: &str, beskrivelse: &str) -> Result<()> {
    if !gyldig_nytt_navn(navn) {
        bail!("Navnet kan bare ha små bokstaver (a–z), tall og bindestrek");
    }
    let beskrivelse = beskrivelse.trim();
    if beskrivelse.is_empty() || beskrivelse.len() > 300 || beskrivelse.contains('\n') {
        bail!("Beskrivelsen må være én linje, høyst 300 tegn");
    }
    let gruppe = app.gh.gruppe(gruppe).await?.navn;
    let _en_om_gangen = app.bytte.lock().await;
    let m = mappe(app, navn);
    // Navnet må være ledig i ~/dev uansett hvem som eier repoet der.
    if std::fs::read_dir(&app.o.dev)?.flatten().any(|p| p.file_name().to_string_lossy().eq_ignore_ascii_case(navn)) {
        bail!("~/dev/{navn} finnes fra før");
    }
    app.gh.opprett(&gruppe, navn, beskrivelse).await?;
    app.repoer.lock().await.remove(&gruppe.to_lowercase());
    let dato = chrono::Local::now().format("%d.%m.%Y").to_string();
    kopier_mal(&app.o.hugr.join("mal"), &m, &[("__NAVN__", navn), ("__BESKRIVELSE__", beskrivelse), ("__ORG__", &gruppe), ("__DATO__", &dato)])?;
    let url = adresse(app, &gruppe, navn);
    for kommando in [
        vec!["init", "-b", "main"],
        vec!["add", "-A"],
        vec!["commit", "-m", "Prosjektet opprettet fra malen i Ravnkodr"],
        vec!["remote", "add", "origin", &url],
        vec!["push", "-u", "origin", "main"],
    ] {
        kjor("git", &kommando, &m, 120).await.map_err(|e| anyhow!("git {} feilet: {}", kommando[0], hale(&e, 4)))?;
    }
    aapne_uten_laas(app, &gruppe, navn).await?;
    start_container(app, navn).await;
    Ok(())
}

/// Det som bare finnes i arbeidskopien, og som går tapt når Prosjektet slettes.
#[derive(Serialize, Default)]
pub struct Usikret {
    /// Filer som er endret eller nye, og ikke committet.
    pub endret: usize,
    /// Commits som ikke er pushet til GitHub.
    pub upushet: usize,
}

pub async fn usikret(app: &App, gruppe: &str, repo: &str) -> Result<Usikret> {
    let gruppe = app.gh.gruppe(gruppe).await?.navn;
    let Some(mappenavn) = arbeidskopier(&app.o.dev).remove(&nokkel(&gruppe, repo)) else { return Ok(Usikret::default()) };
    let m = mappe(app, &mappenavn);
    let endret = kjor("git", &["status", "--porcelain"], &m, 20).await.map(|t| t.lines().filter(|l| !l.trim().is_empty()).count()).unwrap_or(0);
    let upushet = kjor("git", &["rev-list", "--count", "--branches", "--not", "--remotes"], &m, 20).await.ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    Ok(Usikret { endret, upushet })
}

/// Sletter et Prosjekt for godt: containerne og imagene fjernes, repoet
/// slettes hos GitHub, og arbeidskopien og samtalene slettes fra raven.
/// Det finnes ingen papirkurv (Jørn 5.12.2026). Stripen spør først.
pub async fn slett(app: &Arc<App>, gruppe: &str, repo: &str) -> Result<()> {
    if !gyldig_navn(repo) {
        bail!("«{repo}» er ikke et gyldig navn på et Prosjekt");
    }
    let gruppe = app.gh.gruppe(gruppe).await?.navn;
    let _en_om_gangen = app.bytte.lock().await;
    let mappenavn = arbeidskopier(&app.o.dev).remove(&nokkel(&gruppe, repo));
    if let Some(mappenavn) = &mappenavn {
        let m = mappe(app, mappenavn);
        // Ravnkodr kan ikke rive ned containeren den selv kjører i.
        if er_ravnkodr(app, &m) {
            bail!("Ravnkodr kan ikke slette seg selv. Ingenting er slettet.");
        }
        if app.t.lock().await.aapent.as_deref() == Some(mappenavn.as_str()) {
            lukk_uten_laas(app).await?;
        }
        if compose_fil(&m).is_some() {
            if let Err(e) = kjor("docker", &["compose", "down", "--rmi", "local", "--remove-orphans"], &m, 180).await {
                bail!("Containeren lot seg ikke fjerne: {}. Ingenting er slettet.", hale(&e, 3));
            }
        }
        // Containere startet fra undermapper har sine egne Compose-prosjekter.
        for prosjekt in containere(&m).await.2 {
            if let Err(e) = kjor("docker", &["compose", "-p", &prosjekt, "down", "--remove-orphans"], Path::new("/"), 180).await {
                bail!("Containerne i Compose-prosjektet «{prosjekt}» lot seg ikke fjerne: {}. Ingenting er slettet.", hale(&e, 3));
            }
        }
    }
    app.gh.slett(&gruppe, repo).await?;
    app.repoer.lock().await.remove(&gruppe.to_lowercase());
    let Some(mappenavn) = mappenavn else { return Ok(()) };
    app.t.lock().await.stoppet_her.retain(|s| *s != mappenavn);
    lagre_tilstand(app).await;
    let samtaler = hugr::lager(app, Some(&mappenavn));
    if samtaler.exists() {
        let _ = tokio::fs::remove_dir_all(&samtaler).await;
    }
    // Bildene agentene har tatt av websiden.
    let _ = tokio::fs::remove_dir_all(crate::nettleser::bevismappe(app, &mappenavn)).await;
    // Filene brukeren har lastet opp til samtalene.
    let _ = tokio::fs::remove_dir_all(crate::innboks::mappe(app, &mappenavn)).await;
    // Vinduet som hadde Prosjektet åpent, lager mappen på nytt idet det
    // lastes om (prøvd 5.12.2026). Den er da tom, og fjernes etterpå.
    // `remove_dir` tar bare en tom mappe, så et nytt Prosjekt med samme
    // navn mister ingenting.
    tokio::spawn(async move {
        for _ in 0..4 {
            tokio::time::sleep(Duration::from_secs(10)).await;
            let _ = tokio::fs::remove_dir(&samtaler).await;
        }
    });
    tokio::fs::remove_dir_all(mappe(app, &mappenavn))
        .await
        .map_err(|e| anyhow!("Repoet er slettet hos GitHub, men arbeidskopien i ~/dev/{mappenavn} lot seg ikke slette helt: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod prover {
    use super::*;

    #[test]
    fn github_navn_leser_alle_formene() {
        assert_eq!(github_navn("git@github-kode15:KODE15AS/web-gateway.git").as_deref(), Some("kode15as/web-gateway"));
        assert_eq!(github_navn("github-kode15:KODE15AS/KODE15AS").as_deref(), Some("kode15as/kode15as"));
        assert_eq!(github_navn("https://github.com/Ravnkodr/2026-12-04-prove-web.git").as_deref(), Some("ravnkodr/2026-12-04-prove-web"));
        assert_eq!(github_navn("https://x-access-token:abc@github.com/Cadifai-SKAPE/prosjekta/").as_deref(), Some("cadifai-skape/prosjekta"));
        assert_eq!(github_navn("git@gitlab.com:noen/annet.git"), None);
    }

    #[test]
    fn lenker_leser_tabellen_under_lenker() {
        let m = std::env::temp_dir().join(format!("ravnkodr-lenker-{}", std::process::id()));
        std::fs::create_dir_all(&m).unwrap();
        std::fs::write(
            m.join("README.md"),
            "# x\n\n## Lenker\n\n| Hva | Tilgang | URL |\n|---|---|---|\n| **Web-UI** | 🔒 Kun tailnettet | [x.kode15.app](https://x.kode15.app/a?b=1) |\n| Repo | 🔒 | https://github.com/KODE15AS/x |\n| Uten adresse | 🔒 | Ikke eksponert |\n\n## Annet\n\n| Hva | T | URL |\n|---|---|---|\n| Nei | x | https://ikke.med |\n",
        )
        .unwrap();
        let l = lenker(&m);
        std::fs::remove_dir_all(&m).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].hva.as_str(), l[0].url.as_str()), ("Web-UI", "https://x.kode15.app/a?b=1"));
        assert_eq!(l[1].url, "https://github.com/KODE15AS/x");
    }
}

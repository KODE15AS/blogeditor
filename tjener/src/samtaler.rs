//! Samtalene i et Prosjekt, slik Zoo Code har lagret dem.
//!
//! Lageret ligger hos Ravnkodr (`hugr::lager`), utenfor repoet. Hver
//! samtale og hver deloppgave er en mappe under `tasks/`, med
//! `history_item.json` (tittel, kostnad, modus) og `ui_messages.json`
//! (det som ble sagt). En samtale er her roten med alle deloppgavene.
//!
//! Lista leses rett fra filene. Å åpne og slette går gjennom Zoo Code
//! selv (utvidelsen), så det Zoo Code husker, stemmer med disken.
//!
//! En samtale ligger her til den er oppsummert. Σ-ut flytter den: Σ-en
//! lagres i Prosjektets repo, og samtalen slettes herfra (`sigma::skriv`).

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use serde_json::{json, Value};

use crate::{hugr, innstillinger::Fasit, sigma, App};

const MAKS_PER_MELDING: usize = 2_000;

/// Én samtale eller deloppgave i lageret.
pub struct Samtale {
    pub id: String,
    pub forelder: Option<String>,
    pub rot: Option<String>,
    /// Da samtalen startet, i millisekunder. `ts` i `history_item.json`
    /// er tiden for siste melding.
    pub startet: i64,
    pub sist: i64,
    pub modus: String,
    /// Navnet brukeren har gitt, ellers tittelen Zoo Code har laget.
    pub tittel: Option<String>,
    /// Det første som ble skrevet.
    pub oppdrag: String,
    pub kostnad: f64,
    pub tokens: u64,
    pub mappe: PathBuf,
}

impl Samtale {
    /// Tittelen, eller starten av oppdraget når Zoo Code ikke har laget en.
    pub fn navn(&self) -> String {
        match &self.tittel {
            Some(t) => t.clone(),
            None => kutt(self.oppdrag.lines().find(|l| !l.trim().is_empty()).unwrap_or("Uten tittel").trim(), 80),
        }
    }
}

pub fn kutt(tekst: &str, maks: usize) -> String {
    if tekst.chars().count() <= maks {
        return tekst.to_string();
    }
    format!("{} …", tekst.chars().take(maks).collect::<String>().trim_end())
}

/// Tiden for første melding i samtalen, i millisekunder.
fn startet(mappe: &Path) -> Option<i64> {
    // Fila kan være stor. Den første tiden står helt i starten.
    use std::io::Read;
    let mut hode = [0u8; 400];
    let n = std::fs::File::open(mappe.join("ui_messages.json")).ok()?.read(&mut hode).ok()?;
    let tekst = String::from_utf8_lossy(&hode[..n]);
    let etter = tekst.split("\"ts\":").nth(1)?;
    etter.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()
}

fn les_en(mappe: &Path) -> Option<Samtale> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(mappe.join("history_item.json")).ok()?).ok()?;
    let streng = |felt: &str| v.get(felt).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let tall = |felt: &str| v.get(felt).and_then(Value::as_u64).unwrap_or(0);
    let sist = v.get("ts").and_then(Value::as_i64).unwrap_or(0);
    Some(Samtale {
        id: streng("id").unwrap_or_else(|| mappe.file_name().unwrap_or_default().to_string_lossy().to_string()),
        forelder: streng("parentTaskId"),
        rot: streng("rootTaskId"),
        startet: startet(mappe).unwrap_or(sist),
        sist,
        modus: streng("mode").unwrap_or_default(),
        tittel: streng("title").or_else(|| streng("autoTitle")),
        oppdrag: streng("task").unwrap_or_default(),
        kostnad: v.get("totalCost").and_then(Value::as_f64).unwrap_or(0.0),
        tokens: tall("tokensIn") + tall("tokensOut"),
        mappe: mappe.to_path_buf(),
    })
}

/// Alle samtalene og deloppgavene i et lager, og hvilken rot hver hører til.
pub struct Lager {
    pub alle: Vec<Samtale>,
    rot_av: HashMap<String, String>,
}

pub fn les(lager: &Path) -> Lager {
    let alle: Vec<Samtale> = match std::fs::read_dir(lager.join("tasks")) {
        Ok(poster) => poster.flatten().filter_map(|p| les_en(&p.path())).collect(),
        Err(_) => Vec::new(),
    };
    let mut rot_av = HashMap::new();
    {
        let etter_id: HashMap<&str, &Samtale> = alle.iter().map(|s| (s.id.as_str(), s)).collect();
        for s in &alle {
            let mut denne = s;
            for _ in 0..50 {
                match denne.rot.as_deref().or(denne.forelder.as_deref()).and_then(|i| etter_id.get(i)) {
                    Some(opp) if opp.id != denne.id => denne = opp,
                    _ => break,
                }
            }
            rot_av.insert(s.id.clone(), denne.id.clone());
        }
    }
    Lager { alle, rot_av }
}

impl Lager {
    pub fn finn(&self, id: &str) -> Option<&Samtale> {
        self.alle.iter().find(|s| s.id == id)
    }

    /// Roten til samtalen `id` hører til.
    pub fn rot(&self, id: &str) -> Option<&Samtale> {
        self.finn(self.rot_av.get(id)?)
    }

    /// Samtalene brukeren selv har startet.
    pub fn rotter(&self) -> impl Iterator<Item = &Samtale> {
        self.alle.iter().filter(|s| self.rot_av.get(&s.id) == Some(&s.id))
    }

    /// Roten og alle deloppgavene under den, eldste først.
    pub fn tre(&self, rot_id: &str) -> Vec<&Samtale> {
        let mut med: Vec<&Samtale> = self.alle.iter().filter(|s| self.rot_av.get(&s.id).map(String::as_str) == Some(rot_id)).collect();
        med.sort_by_key(|s| s.startet);
        med
    }

    /// Den samtalen som sist ble skrevet til.
    pub fn nyeste(&self) -> Option<&Samtale> {
        let endret = |s: &Samtale| std::fs::metadata(s.mappe.join("ui_messages.json")).and_then(|m| m.modified()).ok();
        self.alle.iter().filter(|s| endret(s).is_some()).max_by_key(|s| endret(s)).and_then(|s| self.rot(&s.id))
    }
}

/// Hvor mye modellene har lest og skrevet i samtalen. Tallet endrer seg
/// når samtalen fortsetter, og ikke når den bare åpnes igjen.
pub fn tokens(tre: &[&Samtale]) -> u64 {
    tre.iter().map(|s| s.tokens).sum()
}

/// Går det en samtale i en av mappene akkurat nå? Leses av filene til
/// Zoo Code: det Zoo Code selv svarer på, ser bare sidestolpen, og
/// samtalene her går i en fane. En samtale som nettopp er avbrutt,
/// regnes som i gang til den har stått stille i et minutt.
pub fn gaar<'a>(mapper: impl Iterator<Item = &'a Path>) -> bool {
    let nyeste = mapper
        .filter_map(|m| {
            let fil = m.join("ui_messages.json");
            Some((std::fs::metadata(&fil).ok()?.modified().ok()?, fil))
        })
        .max_by_key(|(tid, _)| *tid);
    let Some((tid, fil)) = nyeste else { return false };
    if tid.elapsed().map_or(true, |d| d > Duration::from_secs(60)) {
        return false;
    }
    let siste = std::fs::read_to_string(fil).ok().and_then(|t| serde_json::from_str::<Vec<Value>>(&t).ok()).and_then(|m| m.last().cloned());
    // En samtale som venter på brukeren, går ikke.
    !siste.is_some_and(|m| m.get("type").and_then(Value::as_str) == Some("ask") && m.get("partial").and_then(Value::as_bool) != Some(true))
}

/// Agentene som var med i samtalen, den som startet den først.
pub fn agenter(f: &Fasit, tre: &[&Samtale]) -> Vec<String> {
    let mut ut: Vec<String> = Vec::new();
    for s in tre {
        // Dirigent het «toppen» til 6.12.2026, og eldre samtaler sier det.
        let modus = if s.modus == "toppen" { f.dirigent.as_str() } else { s.modus.as_str() };
        let navn = f.agent(modus).map(|a| a.navn.clone()).unwrap_or_else(|| s.modus.clone());
        if !navn.is_empty() && !ut.contains(&navn) {
            ut.push(navn);
        }
    }
    ut
}

fn meldinger(s: &Samtale) -> Vec<Value> {
    std::fs::read_to_string(s.mappe.join("ui_messages.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Det som ble sagt og gjort i én samtale, som tekst.
pub fn utskrift(s: &Samtale) -> String {
    let mut ut = format!("## Agent: {}\n", s.modus);
    for (nr, m) in meldinger(s).iter().enumerate() {
        let t = m.get("text").and_then(Value::as_str).unwrap_or_default();
        if t.trim().is_empty() {
            continue;
        }
        let hvem = match (m.get("say").and_then(Value::as_str), m.get("ask").and_then(Value::as_str)) {
            (Some("text"), _) if nr == 0 => "OPPDRAG",
            (Some("text"), _) => "AGENT",
            (Some("user_feedback"), _) => "BRUKER",
            (Some("completion_result"), _) | (_, Some("completion_result")) => "FERDIG",
            (Some("command_output"), _) => "UTSKRIFT",
            (Some("error"), _) => "FEIL",
            (Some("subtask_result"), _) => "SVAR FRA DELOPPGAVE",
            (_, Some("command")) => "KOMMANDO",
            (_, Some("followup")) => "SPØRSMÅL",
            (_, Some("tool")) => {
                // Bare hvilket verktøy og hvilken fil, ikke innholdet.
                let v: Value = serde_json::from_str(t).unwrap_or(Value::Null);
                let verktoy = v.get("tool").and_then(Value::as_str).unwrap_or("verktøy");
                let sti = v.get("path").or(v.get("mode")).and_then(Value::as_str).unwrap_or_default();
                ut.push_str(&format!("VERKTØY: {verktoy} {sti}\n"));
                continue;
            }
            (_, Some("use_mcp_server")) => "MCP",
            _ => continue,
        };
        let t = t.trim();
        let t = if t.chars().count() > MAKS_PER_MELDING { format!("{} … [kuttet]", t.chars().take(MAKS_PER_MELDING).collect::<String>()) } else { t.to_string() };
        ut.push_str(&format!("{hvem}: {t}\n"));
    }
    ut
}

/// Σ-ene, planene og overleveringene brukeren har satt inn i samtalen:
/// stiene som står i det brukeren selv har skrevet til agenten.
pub fn satt_inn(rot: &Samtale) -> Vec<String> {
    let mut ut: Vec<String> = Vec::new();
    for (nr, m) in meldinger(rot).iter().enumerate() {
        let say = m.get("say").and_then(Value::as_str);
        if !(say == Some("user_feedback") || (say == Some("text") && nr == 0)) {
            continue;
        }
        for sti in sigma::stier_i(m.get("text").and_then(Value::as_str).unwrap_or_default()) {
            if !ut.contains(&sti) {
                ut.push(sti);
            }
        }
    }
    ut
}

/// Samtalen som vises i ruten nå, slik utvidelsen har meldt den.
/// `None` når ruten viser en tom samtale.
pub fn vises(app: &App, l: &Lager) -> Option<String> {
    l.rot(&meldt(app)?).map(|r| r.id.clone())
}

/// Navnet på agenten som går i ruten nå: den som har samtalen eller
/// deloppgaven utvidelsen sist meldte.
pub fn agent_naa(app: &App, f: &Fasit, repo: &str) -> Option<String> {
    let l = les(&hugr::lager(app, Some(repo)));
    let modus = l.finn(&meldt(app)?)?.modus.clone();
    f.agent(&modus).map(|a| a.navn.clone())
}

/// Id-en utvidelsen sist meldte: samtalen eller deloppgaven som går i ruten.
fn meldt(app: &App) -> Option<String> {
    let t = std::fs::read_to_string(app.o.hjem.join(".ravnkodr/samtale.json")).ok()?;
    serde_json::from_str::<Value>(&t).ok()?.get("id")?.as_str().map(str::to_string)
}

#[derive(Serialize, Clone)]
pub struct SigmaKort {
    /// Stien i Prosjektets repo, og nummeret på Σ-en.
    pub sti: String,
    pub nr: Option<u32>,
    /// Samtalen har ikke fortsatt etter at Σ ble skrevet. Da gjenstår
    /// bare å slette samtalen: Σ-ut gjør det uten å skrive på nytt.
    pub fersk: bool,
}

#[derive(Serialize)]
pub struct SamtaleUt {
    pub id: String,
    pub tittel: String,
    pub oppdrag: String,
    pub startet: i64,
    pub sist: i64,
    pub kostnad: f64,
    /// Agentene som var med, den som startet samtalen først.
    pub agenter: Vec<String>,
    pub deloppgaver: usize,
    pub sigma: Option<SigmaKort>,
    /// Samtalen står i ruten nå.
    pub vises: bool,
}

/// Σ-en til en samtale, når den har en.
pub fn sigma_for(sigmaer: &[sigma::Sigma], rot_id: &str, tokens: u64) -> Option<SigmaKort> {
    sigmaer
        .iter()
        .find(|s| s.slag == sigma::Slag::Sigma && s.samtale.as_deref() == Some(rot_id))
        .map(|s| SigmaKort { sti: s.sti.clone(), nr: s.nr, fersk: s.tokens == Some(tokens) })
}

fn ut(f: &Fasit, l: &Lager, r: &Samtale, sigmaer: &[sigma::Sigma], vises: Option<&str>) -> SamtaleUt {
    let med = l.tre(&r.id);
    SamtaleUt {
        id: r.id.clone(),
        tittel: r.navn(),
        oppdrag: kutt(r.oppdrag.trim(), 400),
        startet: r.startet,
        sist: med.iter().map(|s| s.sist).max().unwrap_or(r.sist),
        kostnad: med.iter().map(|s| s.kostnad).sum(),
        agenter: agenter(f, &med),
        deloppgaver: med.len().saturating_sub(1),
        sigma: sigma_for(sigmaer, &r.id, tokens(&med)),
        vises: vises == Some(r.id.as_str()),
    }
}

/// Samtalene i Prosjektet som er åpent, nyeste først.
pub async fn liste(app: &App) -> Result<Vec<SamtaleUt>> {
    let f = crate::innstillinger::les_fasit(app)?;
    let repo = app.t.lock().await.aapent.clone();
    let l = les(&hugr::lager(app, repo.as_deref()));
    let sigmaer = repo.as_deref().map(|r| sigma::liste(&crate::prosjekt::mappe(app, r))).unwrap_or_default();
    let vises = vises(app, &l);
    let mut ut: Vec<SamtaleUt> = l.rotter().map(|r| ut(&f, &l, r, &sigmaer, vises.as_deref())).collect();
    ut.sort_by_key(|s| std::cmp::Reverse(s.sist));
    Ok(ut)
}

/// Samtalen i ruten, til linjen over den.
pub fn denne(app: &App, f: &Fasit, repo: Option<&str>) -> Option<SamtaleUt> {
    // Tom rute: da trengs ikke lageret.
    meldt(app)?;
    let l = les(&hugr::lager(app, repo));
    let id = vises(app, &l)?;
    let r = l.finn(&id)?;
    let sigmaer = repo.map(|r| sigma::liste(&crate::prosjekt::mappe(app, r))).unwrap_or_default();
    Some(ut(f, &l, r, &sigmaer, Some(&id)))
}

fn svar(svar: Option<Value>, ellers: &str) -> Result<()> {
    match svar {
        Some(v) if v.get("ok").and_then(Value::as_bool) == Some(true) => Ok(()),
        Some(v) => bail!("{}", v.get("feil").and_then(Value::as_str).unwrap_or(ellers)),
        None => bail!("Editoren svarte ikke. Samtalene styres av Zoo Code, som bare arbeider mens et vindu er åpent."),
    }
}

async fn finn_rot(app: &App, id: &str) -> Result<(String, Vec<PathBuf>)> {
    let repo = app.t.lock().await.aapent.clone();
    let l = les(&hugr::lager(app, repo.as_deref()));
    let r = l.rot(id).filter(|r| r.id == id).ok_or_else(|| anyhow!("Samtalen finnes ikke i dette Prosjektet"))?;
    Ok((r.id.clone(), l.tre(&r.id).iter().map(|s| s.mappe.clone()).collect()))
}

/// Viser samtalen i ruten, så den kan fortsettes.
pub async fn aapne(app: &App, id: &str) -> Result<()> {
    let (id, _) = finn_rot(app, id).await?;
    svar(hugr::kommando(app, json!({ "kommando": "aapne", "id": id }), Duration::from_secs(10)).await, "Samtalen lot seg ikke åpne.")
}

/// Sletter samtalen og deloppgavene for godt. Σ-en i Prosjektets repo blir stående.
/// Σ-ut ender her, når Σ-en er hos GitHub.
pub async fn slett(app: &App, id: &str) -> Result<()> {
    let (id, mapper) = finn_rot(app, id).await?;
    svar(hugr::kommando(app, json!({ "kommando": "slett_samtale", "id": id }), Duration::from_secs(15)).await, "Samtalen lot seg ikke slette.")?;
    // Zoo Code har glemt samtalen. Det som måtte stå igjen på disken, fjernes.
    for m in mapper {
        if m.exists() {
            let _ = std::fs::remove_dir_all(&m);
        }
    }
    Ok(())
}

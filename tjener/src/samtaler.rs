//! Samtalene med agentene, slik Zoo Code har lagret dem.
//!
//! Lageret ligger i `data/samtaler` (`hugr::lager`). Hver
//! samtale og hver deloppgave er en mappe under `tasks/`, med
//! `history_item.json` (tittel, kostnad, modus) og `ui_messages.json`
//! (det som ble sagt). En samtale er her roten med alle deloppgavene.
//!
//! Lista leses rett fra filene. Å åpne og slette går gjennom Zoo Code
//! selv (utvidelsen), så det Zoo Code husker, stemmer med disken.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use serde_json::{json, Value};

use crate::{hugr, innstillinger::Fasit, App};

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
        // Hovedagenten het «toppen» til 6.12.2026 og «dirigent» til
        // 24.12.2026, og eldre samtaler sier det.
        let modus = if s.modus == "toppen" || (s.modus == "dirigent" && f.agent("dirigent").is_none()) { f.dirigent.as_str() } else { s.modus.as_str() };
        let navn = f.agent(modus).map(|a| a.navn.clone()).unwrap_or_else(|| s.modus.clone());
        if !navn.is_empty() && !ut.contains(&navn) {
            ut.push(navn);
        }
    }
    ut
}

/// Samtalen som vises i ruten nå, slik utvidelsen har meldt den.
/// `None` når ruten viser en tom samtale.
pub fn vises(app: &App, l: &Lager) -> Option<String> {
    l.rot(&meldt(app)?).map(|r| r.id.clone())
}

/// Id-en utvidelsen sist meldte: samtalen eller deloppgaven som går i ruten.
fn meldt(app: &App) -> Option<String> {
    let t = std::fs::read_to_string(app.o.hjem.join(".blogeditor/samtale.json")).ok()?;
    serde_json::from_str::<Value>(&t).ok()?.get("id")?.as_str().map(str::to_string)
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
    /// Samtalen står i ruten nå.
    pub vises: bool,
}

fn ut(f: &Fasit, l: &Lager, r: &Samtale, vises: Option<&str>) -> SamtaleUt {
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
        vises: vises == Some(r.id.as_str()),
    }
}

/// Samtalene som ligger hos Blogeditor, nyeste først.
pub fn liste(app: &App) -> Result<Vec<SamtaleUt>> {
    let f = crate::innstillinger::les_fasit(app)?;
    let l = les(&hugr::lager(app));
    let vises = vises(app, &l);
    let mut ut: Vec<SamtaleUt> = l.rotter().map(|r| ut(&f, &l, r, vises.as_deref())).collect();
    ut.sort_by_key(|s| std::cmp::Reverse(s.sist));
    Ok(ut)
}

/// Samtalen i ruten, til linjen over den.
pub fn denne(app: &App, f: &Fasit) -> Option<SamtaleUt> {
    // Tom rute: da trengs ikke lageret.
    meldt(app)?;
    let l = les(&hugr::lager(app));
    let id = vises(app, &l)?;
    let r = l.finn(&id)?;
    Some(ut(f, &l, r, Some(&id)))
}

fn svar(svar: Option<Value>, ellers: &str) -> Result<()> {
    match svar {
        Some(v) if v.get("ok").and_then(Value::as_bool) == Some(true) => Ok(()),
        Some(v) => bail!("{}", v.get("feil").and_then(Value::as_str).unwrap_or(ellers)),
        None => bail!("Editoren svarte ikke. Samtalene styres av Zoo Code, som bare arbeider mens et vindu er åpent."),
    }
}

fn finn_rot(app: &App, id: &str) -> Result<(String, Vec<PathBuf>)> {
    let l = les(&hugr::lager(app));
    let r = l.rot(id).filter(|r| r.id == id).ok_or_else(|| anyhow!("Samtalen finnes ikke"))?;
    Ok((r.id.clone(), l.tre(&r.id).iter().map(|s| s.mappe.clone()).collect()))
}

/// Viser samtalen i ruten, så den kan fortsettes.
pub async fn aapne(app: &App, id: &str) -> Result<()> {
    let (id, _) = finn_rot(app, id)?;
    svar(hugr::kommando(app, json!({ "kommando": "aapne", "id": id }), Duration::from_secs(10)).await, "Samtalen lot seg ikke åpne.")
}

/// Sletter samtalen og deloppgavene for godt.
pub async fn slett(app: &App, id: &str) -> Result<()> {
    let (id, mapper) = finn_rot(app, id)?;
    svar(hugr::kommando(app, json!({ "kommando": "slett_samtale", "id": id }), Duration::from_secs(15)).await, "Samtalen lot seg ikke slette.")?;
    // Zoo Code har glemt samtalen. Det som måtte stå igjen på disken, fjernes.
    for m in mapper {
        if m.exists() {
            let _ = std::fs::remove_dir_all(&m);
        }
    }
    Ok(())
}

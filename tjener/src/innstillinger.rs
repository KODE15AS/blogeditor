//! Fasiten for agentene (`hugr/agenter.json`) og valgene Jørn gjør i
//! Innstillinger (`data/innstillinger.json`).
//!
//! Opper har over tusen modeller. Jørn velger derfor i to steg: først
//! lista si (fanen «Modeller»), så modellen for hver agent fra den lista
//! (fanen «Agenter»). Hver agent er sitt eget trinn, med modusen som
//! navn. Lista ligger i innstillingene. Startlista står i `agenter.json`
//! og gjelder til han har laget sin egen. Det Opper ikke slipper gjennom
//! (regler for modelltilgang hos Opper), kan ikke velges.

use std::{
    collections::{BTreeMap, HashMap},
    time::{Duration, Instant},
};

use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::App;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Trinn {
    pub modell: String,
    /// Tomt: modellens eget tenkenivå.
    #[serde(default)]
    pub tenkenivaa: String,
}

#[derive(Clone, Deserialize)]
pub struct Agent {
    pub modus: String,
    pub navn: String,
    pub trinn: String,
    pub grupper: Vec<Value>,
    pub gjor: String,
    pub rolle: String,
    /// Agenten leser bare: den får MCP-tjeneren uten verktøyene som endrer.
    #[serde(default)]
    pub bare_lese: bool,
}

#[derive(Clone, Deserialize)]
pub struct Fasit {
    pub trinn: Vec<String>,
    pub standard: BTreeMap<String, Trinn>,
    /// Startlista over modeller å velge mellom. Standardmodellene er
    /// alltid med.
    #[serde(default)]
    pub modeller: Vec<String>,
    /// Trinnet et trinn het før: valget derfra tas med fra innstillinger
    /// som er lagret før det fikk nytt navn.
    #[serde(default)]
    pub fra: BTreeMap<String, String>,
    /// Modusen Jørn snakker med når han ikke velger agent selv: den som
    /// deler ut arbeidet (Orchestrator i Zoo Code).
    pub dirigent: String,
    pub agenter: Vec<Agent>,
}

impl Fasit {
    pub fn agent(&self, modus: &str) -> Option<&Agent> {
        self.agenter.iter().find(|a| a.modus == modus)
    }
}

pub fn les_fasit(app: &App) -> Result<Fasit> {
    let sti = app.o.hugr.join("agenter.json");
    let f: Fasit = serde_json::from_str(&std::fs::read_to_string(&sti)?).map_err(|e| anyhow!("{}: {e}", sti.display()))?;
    for a in &f.agenter {
        if !f.trinn.contains(&a.trinn) {
            bail!("agenter.json: «{}» har ukjent trinn «{}»", a.modus, a.trinn);
        }
    }
    if f.agent(&f.dirigent).is_none() {
        bail!("agenter.json: dirigent «{}» er ikke en agent", f.dirigent);
    }
    for t in &f.trinn {
        if !f.standard.contains_key(t) {
            bail!("agenter.json: trinnet «{t}» mangler i «standard»");
        }
    }
    Ok(f)
}

/// Valgene i Innstillinger.
#[derive(Clone, Serialize, Deserialize)]
pub struct Innstillinger {
    /// Hvem brukeren snakker med: «dirigent» (alltid hovedagenten) eller
    /// «velg» (agenten velges i linjen over samtalen).
    pub samtale: String,
    /// Modellen og tenkenivået for hvert trinn.
    pub trinn: BTreeMap<String, Trinn>,
    /// Lista Jørn velger modell fra: id-ene hos Opper. Modellen til
    /// hvert trinn står alltid i den.
    #[serde(default)]
    pub modeller: Vec<String>,
    /// Tak per oppdrag. Når taket nås, spør Zoo Code. Tomt: ikke noe tak.
    pub tak_kall: Option<u32>,
    pub tak_kostnad: Option<f64>,
}

/// Startlista: den i fasiten, og standardmodellen til hvert trinn.
fn startliste(f: &Fasit) -> Vec<String> {
    let mut ut: Vec<String> = Vec::new();
    for id in f.modeller.iter().chain(f.trinn.iter().map(|t| &f.standard[t].modell)) {
        if !id.trim().is_empty() && !ut.contains(id) {
            ut.push(id.clone());
        }
    }
    ut
}

fn standard(f: &Fasit) -> Innstillinger {
    Innstillinger {
        samtale: "dirigent".into(),
        trinn: f.standard.clone(),
        modeller: startliste(f),
        tak_kall: Some(60),
        tak_kostnad: Some(5.0),
    }
}

pub fn les(app: &App, f: &Fasit) -> Innstillinger {
    let i = std::fs::read_to_string(app.o.data.join("innstillinger.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Innstillinger>(&t).ok())
        .unwrap_or_else(|| standard(f));
    ordne(f, i)
}

/// Innstillingene slik fasiten er nå: ett valg for hvert trinn, og
/// modellene deres i lista.
fn ordne(f: &Fasit, mut i: Innstillinger) -> Innstillinger {
    // Et trinn som er nytt i fasiten, får valget fra trinnet det het før,
    // ellers standarden. Et som er borte, fjernes.
    for t in &f.trinn {
        if !i.trinn.contains_key(t) {
            if let Some(gammelt) = f.fra.get(t).and_then(|g| i.trinn.get(g)).cloned() {
                i.trinn.insert(t.clone(), gammelt);
            }
        }
    }
    i.trinn.retain(|k, _| f.trinn.contains(k));
    for t in &f.trinn {
        i.trinn.entry(t.clone()).or_insert_with(|| f.standard[t].clone());
    }
    // Modellen til et trinn står alltid i lista.
    if i.modeller.is_empty() {
        i.modeller = uten_liste(f, &i.trinn);
    }
    for t in &f.trinn {
        let id = &i.trinn[t].modell;
        if !i.modeller.contains(id) {
            i.modeller.push(id.clone());
        }
    }
    i
}

/// Lista når ingen er laget: startlista og modellene trinnene bruker.
fn uten_liste(f: &Fasit, trinn: &BTreeMap<String, Trinn>) -> Vec<String> {
    let mut ut = startliste(f);
    for id in f.trinn.iter().filter_map(|t| trinn.get(t)).map(|t| &t.modell) {
        if !id.trim().is_empty() && !ut.contains(id) {
            ut.push(id.clone());
        }
    }
    ut
}

/// Kontrollerer valgene og lagrer dem. `modeller` er lista fra Opper,
/// eller tom når Opper ikke svarte: da kontrolleres ikke modellnavnene.
pub fn lagre(app: &App, f: &Fasit, i: &Innstillinger, modeller: &[Modell]) -> Result<()> {
    let mut i = i.clone();
    // En side som ble lastet før lista kom, sender ingen liste.
    if i.modeller.is_empty() {
        i.modeller = uten_liste(f, &i.trinn);
    }
    let i = &i;
    if !["dirigent", "velg"].contains(&i.samtale.as_str()) {
        bail!("«samtale» må være «dirigent» eller «velg»");
    }
    for t in &f.trinn {
        let valgt = i.trinn.get(t).ok_or_else(|| anyhow!("trinnet «{t}» mangler"))?;
        if valgt.modell.trim().is_empty() {
            bail!("trinnet «{t}» mangler modell");
        }
        if !i.modeller.contains(&valgt.modell) {
            bail!("trinnet «{t}» bruker {}, som ikke står i lista di. Velg en annen modell for trinnet, eller la den stå i lista.", valgt.modell);
        }
        if let Some(m) = modeller.iter().find(|m| m.id == valgt.modell) {
            if let Some(grunn) = &m.sperret {
                bail!("Opper slipper ikke {} gjennom: {grunn}", m.id);
            }
            if !valgt.tenkenivaa.is_empty() && !m.tenkenivaaer.contains(&valgt.tenkenivaa) {
                bail!("{} har ikke tenkenivået «{}»", m.id, valgt.tenkenivaa);
            }
        } else if !modeller.is_empty() {
            bail!("Opper har ingen modell som heter «{}»", valgt.modell);
        }
    }
    if i.trinn.keys().any(|k| !f.trinn.contains(k)) {
        bail!("ukjent trinn");
    }
    if i.modeller.len() > 200 {
        bail!("lista har over 200 modeller");
    }
    for (nr, id) in i.modeller.iter().enumerate() {
        if id.trim().is_empty() || id.trim() != id || id.len() > 200 {
            bail!("lista har et ugyldig modellnavn");
        }
        if i.modeller[..nr].contains(id) {
            bail!("{id} står to ganger i lista");
        }
    }
    if i.tak_kostnad.is_some_and(|k| !(k > 0.0)) || i.tak_kall == Some(0) {
        bail!("et tak må være større enn null");
    }
    let sti = app.o.data.join("innstillinger.json");
    std::fs::write(&sti, serde_json::to_string_pretty(i)? + "\n")?;
    Ok(())
}

/// En modell hos Opper som kan brukes av en agent.
#[derive(Clone, Serialize)]
pub struct Modell {
    pub id: String,
    pub navn: String,
    pub kontekst: u64,
    /// Det lengste svaret modellen kan gi, i tokens, når Opper oppgir
    /// det. Tenkingen teller med.
    pub maks_ut: Option<u64>,
    pub tenkenivaaer: Vec<String>,
    pub bilder: bool,
    /// Dollar per million tokens.
    pub pris_inn: f64,
    pub pris_ut: f64,
    /// Prisen for det som leses fra og skrives til mellomlageret hos
    /// leverandøren, når Opper oppgir den.
    pub pris_les: Option<f64>,
    pub pris_skriv: Option<f64>,
    /// Tillegget for lange kall, når modellen har det.
    pub tillegg: Option<Tillegg>,
    /// Modellen gjenbruker bare det som er merket i kallet (Anthropic).
    /// De andre gjenbruker starten av samtalen av seg selv. Prøvd mot
    /// Opper 5. desember 2026, se docs/2026-12-05-modeller-og-mellomlager.md.
    pub merker_mellomlager: bool,
    /// Den som har laget modellen, for eksempel «Anthropic».
    pub produsent: String,
    /// Den som kjører den, for eksempel «AWS». Tom for en samling.
    pub leverandor: String,
    /// Produsenten kjører den selv, i vanlig utgave.
    pub egen: bool,
    /// En annen utgave enn den vanlige hos leverandøren: «priority»,
    /// «flex» og lignende. Tom for den vanlige.
    pub utgave: String,
    /// Datoen modellen kom, og datoen Opper tar den ut. Tomme når
    /// Opper ikke oppgir dem.
    pub utgitt: String,
    pub tas_ut: String,
    /// Ett navn for flere leverandører: Opper velger hvem som kjører.
    pub samling: bool,
    /// Slik Opper oppgir det: «very_fast», «fast», «medium», «slow»,
    /// og «good», «great», «best». Tomt når Opper ikke sier noe.
    pub fart: String,
    pub kvalitet: String,
    /// Grunnen når Opper ikke slipper modellen gjennom (regler for
    /// modelltilgang hos Opper).
    pub sperret: Option<String>,
}

/// Et kall med flere tokens inn enn `over` koster `inn` ganger så mye
/// for det som går inn, og `ut` ganger så mye for det som kommer ut.
#[derive(Clone, Copy, Serialize)]
pub struct Tillegg {
    pub over: u64,
    pub inn: f64,
    pub ut: f64,
}

fn pris_om(v: &Value, felt: &str) -> Option<f64> {
    let per_token = v.pointer(&format!("/pricing/{felt}")).and_then(|p| p.as_str().and_then(|s| s.parse::<f64>().ok()).or(p.as_f64()))?;
    Some((per_token * 1e6 * 1e4).round() / 1e4)
}

fn pris(v: &Value, felt: &str) -> f64 {
    pris_om(v, felt).unwrap_or(0.0)
}

/// Språkmodellene hos Opper som kan kalle verktøy. Lista huskes i ti
/// minutter. Svarer Opper ikke, brukes den forrige lista.
pub async fn modeller(app: &App) -> Vec<Modell> {
    let mut husket = app.modeller.lock().await;
    if let Some((tid, liste)) = husket.as_ref() {
        if tid.elapsed() < Duration::from_secs(600) {
            return liste.clone();
        }
    }
    match hent_modeller(app).await {
        Ok(liste) => {
            *husket = Some((Instant::now(), liste.clone()));
            liste
        }
        Err(e) => {
            eprintln!("Modellista fra Opper: {e}");
            husket.as_ref().map(|(_, l)| l.clone()).unwrap_or_default()
        }
    }
}

/// Det katalogen hos Opper sier om én modell hos én leverandør.
struct Detalj {
    produsent: String,
    produsent_id: String,
    leverandor: String,
    utgave: String,
    utgitt: String,
    tas_ut: String,
    fart: String,
    kvalitet: String,
    tillegg: Option<Tillegg>,
    sperret: Option<String>,
}

fn tillegg(pris: &Value) -> Option<Tillegg> {
    let over = pris.get("input_surcharge_threshold_tokens").and_then(Value::as_u64)?;
    let faktor = |felt: &str| pris.get(felt).and_then(Value::as_f64).unwrap_or(1.0);
    Some(Tillegg { over, inn: faktor("input_surcharge_multiplier"), ut: faktor("output_surcharge_multiplier") })
}

/// Hvorfor Opper ikke slipper modellen gjennom. Opper sier hvem som
/// sperrer (`blocked_by`) og noen ganger grunnen (`reason`). Av
/// verdiene er bare «entitlement» sett her; resten vises som Opper
/// skriver dem.
fn sperring(policy: &Value) -> Option<String> {
    if policy.get("allowed").and_then(Value::as_bool) != Some(false) {
        return None;
    }
    let tekst = |felt: &str| policy.get(felt).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
    let hva = match tekst("blocked_by") {
        Some("entitlement") => "ikke med i avtalen med Opper".to_string(),
        Some(hvem) => format!("sperret hos Opper ({hvem})"),
        None => "sperret hos Opper".to_string(),
    };
    Some(match tekst("reason") {
        Some(grunn) => format!("{hva}: {grunn}"),
        None => hva,
    })
}

/// Katalogen hos Opper, med hva reglene for modelltilgang sier om hver
/// modell. Den ligger ved siden av adressen agentene kaller, og er ikke
/// der når `OPPER_BASE` peker et annet sted.
async fn hent_detaljer(app: &App, nokkel: &str) -> Result<HashMap<String, Detalj>> {
    let rot = app.o.opper_base.trim_end_matches('/').strip_suffix("/compat").ok_or_else(|| anyhow!("OPPER_BASE slutter ikke på /compat"))?;
    let mut ut = HashMap::new();
    let mut fra = 0u64;
    for _ in 0..20 {
        let v: Value = app
            .http
            .get(format!("{rot}/models?include=policy&type=llm&limit=2000&offset={fra}"))
            .bearer_auth(&nokkel)
            .timeout(Duration::from_secs(40))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        for m in v.get("models").and_then(Value::as_array).cloned().unwrap_or_default() {
            let Some(id) = m.get("id").and_then(Value::as_str) else { continue };
            let tekst = |sti: &str| m.pointer(sti).and_then(Value::as_str).unwrap_or_default().to_string();
            ut.insert(
                id.to_string(),
                Detalj {
                    produsent: tekst("/maker/display_name"),
                    produsent_id: tekst("/maker/slug"),
                    leverandor: tekst("/provider/display_name"),
                    utgave: tekst("/service_tier"),
                    utgitt: tekst("/release/date"),
                    tas_ut: tekst("/retired_at").chars().take(10).collect(),
                    fart: tekst("/speed"),
                    kvalitet: tekst("/quality"),
                    tillegg: m.get("pricing").and_then(tillegg),
                    sperret: m.get("policy").and_then(sperring),
                },
            );
        }
        match (v.get("has_more").and_then(Value::as_bool), v.get("next_offset").and_then(Value::as_u64)) {
            (Some(true), Some(neste)) if neste > fra => fra = neste,
            _ => break,
        }
    }
    Ok(ut)
}

/// Kjører produsenten modellen selv, i vanlig utgave? `forstavelse`
/// er det som står foran skråstreken i id-en. Et tillegg etter kolon
/// er en region, og «priority», «flex» og lignende er andre utgaver.
fn er_egen(forstavelse: &str, produsent_id: &str, utgave: &str) -> bool {
    let n = |s: &str| s.replace('-', "").to_lowercase();
    let (f, p) = (n(forstavelse), n(produsent_id));
    utgave.is_empty() && !forstavelse.contains(':') && !p.is_empty() && (f == p || (p == "google" && f == "gemini"))
}

async fn hent_modeller(app: &App) -> Result<Vec<Modell>> {
    let nokkel = app.o.opper_nokkel().ok_or_else(|| anyhow!("nøkkelen til Opper er ikke levert"))?;
    let v: Value = app
        .http
        .get(format!("{}/models", app.o.opper_base))
        .bearer_auth(&nokkel)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    // Uten katalogen vises modellene likevel, med det lista selv sier.
    let detaljer = hent_detaljer(app, &nokkel).await.unwrap_or_else(|e| {
        eprintln!("Katalogen fra Opper: {e}");
        HashMap::new()
    });
    let produsentnavn: HashMap<&str, &str> = detaljer.values().filter(|d| !d.produsent_id.is_empty() && !d.produsent.is_empty()).map(|d| (d.produsent_id.as_str(), d.produsent.as_str())).collect();
    let mut ut = Vec::new();
    for m in v.get("data").and_then(Value::as_array).cloned().unwrap_or_default() {
        let evner: Vec<&str> = m.pointer("/opper/capabilities").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        if m.pointer("/opper/type").and_then(Value::as_str) != Some("llm") || !evner.contains(&"tools") {
            continue;
        }
        let Some(id) = m.get("id").and_then(Value::as_str) else { continue };
        let samling = m.pointer("/opper/kind").and_then(Value::as_str) == Some("pool");
        let medlemmer: Vec<&str> = m.pointer("/opper/members").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        // En samling har det første medlemmet katalogen kjenner, som kilde.
        let d = if samling { medlemmer.iter().find_map(|id| detaljer.get(*id)) } else { detaljer.get(id) };
        let forstavelse = id.split_once('/').map(|(f, _)| f).unwrap_or_default();
        let produsent_id = m.pointer("/opper/maker").and_then(Value::as_str).or(d.map(|d| d.produsent_id.as_str())).unwrap_or_default();
        let utgave = d.map(|d| d.utgave.as_str()).unwrap_or_default();
        let sperret = if samling {
            // En samling er sperret når alle leverandørene i den er det.
            let kjente: Vec<&Detalj> = medlemmer.iter().filter_map(|id| detaljer.get(*id)).collect();
            (!kjente.is_empty() && kjente.iter().all(|d| d.sperret.is_some())).then(|| "alle leverandørene av modellen er sperret hos Opper".to_string())
        } else {
            d.and_then(|d| d.sperret.clone())
        };
        ut.push(Modell {
            id: id.to_string(),
            navn: m.pointer("/opper/display_name").and_then(Value::as_str).unwrap_or(id).to_string(),
            kontekst: m.get("context_length").and_then(Value::as_u64).unwrap_or(200_000),
            maks_ut: m.pointer("/opper/max_output_tokens").and_then(Value::as_u64).filter(|n| *n > 0),
            tenkenivaaer: m
                .pointer("/opper/reasoning/supported")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())
                .unwrap_or_default(),
            bilder: evner.contains(&"vision"),
            pris_inn: pris(&m, "prompt"),
            pris_ut: pris(&m, "completion"),
            pris_les: pris_om(&m, "input_cache_read"),
            pris_skriv: pris_om(&m, "input_cache_write"),
            tillegg: d.and_then(|d| d.tillegg),
            merker_mellomlager: produsent_id == "anthropic",
            produsent: produsentnavn.get(produsent_id).copied().unwrap_or(produsent_id).to_string(),
            leverandor: if samling { String::new() } else { d.map(|d| d.leverandor.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| forstavelse.to_string()) },
            egen: !samling && er_egen(forstavelse, produsent_id, utgave),
            utgave: if samling { String::new() } else { utgave.to_string() },
            utgitt: d.map(|d| d.utgitt.clone()).unwrap_or_default(),
            tas_ut: d.map(|d| d.tas_ut.clone()).unwrap_or_default(),
            samling,
            fart: d.map(|d| d.fart.clone()).unwrap_or_default(),
            kvalitet: d.map(|d| d.kvalitet.clone()).unwrap_or_default(),
            sperret,
        });
    }
    ut.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(ut)
}

#[cfg(test)]
mod prover {
    use super::*;

    #[test]
    fn produsentens_egen_utgave() {
        assert!(er_egen("anthropic", "anthropic", ""));
        assert!(er_egen("gemini", "google", ""));
        assert!(er_egen("alephalpha", "aleph-alpha", ""));
        assert!(!er_egen("anthropic:priority", "anthropic", "priority"));
        assert!(!er_egen("openai", "openai", "flex"));
        assert!(!er_egen("aws", "anthropic", ""));
        assert!(!er_egen("vertexai", "google", ""));
        assert!(!er_egen("xai-zdr", "xai", ""));
        assert!(!er_egen("deepinfra", "", ""));
    }

    #[test]
    fn sperringen_i_klartekst() {
        let p = |s: &str| serde_json::from_str::<Value>(s).unwrap();
        assert_eq!(sperring(&p(r#"{"allowed":true}"#)), None);
        assert_eq!(sperring(&p(r#"{"allowed":false,"blocked_by":"entitlement"}"#)).as_deref(), Some("ikke med i avtalen med Opper"));
        assert_eq!(
            sperring(&p(r#"{"allowed":false,"blocked_by":"project","reason":"not in the allowlist"}"#)).as_deref(),
            Some("sperret hos Opper (project): not in the allowlist")
        );
        assert_eq!(sperring(&p(r#"{"allowed":false}"#)).as_deref(), Some("sperret hos Opper"));
    }

    #[test]
    fn tillegget_for_lange_kall() {
        let p = |s: &str| serde_json::from_str::<Value>(s).unwrap();
        let t = tillegg(&p(r#"{"input":[0.1],"input_surcharge_threshold_tokens":100000,"input_surcharge_multiplier":5,"output_surcharge_multiplier":1.5}"#)).unwrap();
        assert_eq!((t.over, t.inn, t.ut), (100_000, 5.0, 1.5));
        assert!(tillegg(&p(r#"{"input":[4],"output":[20]}"#)).is_none());
    }

    fn fasit() -> Fasit {
        serde_json::from_str(
            r#"{"trinn":["sterk","rask"],"standard":{"sterk":{"modell":"a/stor","tenkenivaa":""},"rask":{"modell":"a/liten","tenkenivaa":""}},
            "modeller":["a/stor","b/annen"],"dirigent":"dirigent","agenter":[{"modus":"dirigent","navn":"Dirigent","trinn":"sterk","grupper":[],"gjor":"","rolle":""}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn startlista_har_standardmodellene() {
        assert_eq!(startliste(&fasit()), vec!["a/stor", "b/annen", "a/liten"]);
        assert_eq!(standard(&fasit()).modeller.len(), 3);
    }

    #[test]
    fn uten_liste_faar_trinnenes_modeller_med() {
        let mut trinn = fasit().standard;
        trinn.get_mut("rask").unwrap().modell = "c/ny".into();
        assert_eq!(uten_liste(&fasit(), &trinn), vec!["a/stor", "b/annen", "a/liten", "c/ny"]);
    }

    #[test]
    fn valget_tas_med_fra_trinnet_det_het_for() {
        let f: Fasit = serde_json::from_str(
            r#"{"trinn":["tekst","bilde","ny"],"fra":{"tekst":"sterk","bilde":"middels","ny":"borte"},
            "standard":{"tekst":{"modell":"a/stor","tenkenivaa":""},"bilde":{"modell":"a/liten","tenkenivaa":""},"ny":{"modell":"a/liten","tenkenivaa":""}},
            "dirigent":"tekst","agenter":[{"modus":"tekst","navn":"Tekst","trinn":"tekst","grupper":[],"gjor":"","rolle":""}]}"#,
        )
        .unwrap();
        let mut i = standard(&fasit());
        i.trinn.get_mut("sterk").unwrap().modell = "c/valgt".into();
        i.trinn.get_mut("sterk").unwrap().tenkenivaa = "high".into();
        i.trinn.insert("middels".into(), Trinn { modell: "d/bilde".into(), tenkenivaa: "low".into() });
        let i = ordne(&f, i);
        assert_eq!(i.trinn.keys().collect::<Vec<_>>(), vec!["bilde", "ny", "tekst"]);
        assert_eq!((i.trinn["tekst"].modell.as_str(), i.trinn["tekst"].tenkenivaa.as_str()), ("c/valgt", "high"));
        assert_eq!(i.trinn["bilde"].modell, "d/bilde");
        assert_eq!(i.trinn["ny"].modell, "a/liten");
        assert!(i.modeller.contains(&"c/valgt".to_string()) && i.modeller.contains(&"d/bilde".to_string()));
        // Det som er lagret etter overgangen, står seg.
        let mut j = i.clone();
        j.trinn.get_mut("tekst").unwrap().modell = "e/annen".into();
        assert_eq!(ordne(&f, j).trinn["tekst"].modell, "e/annen");
    }
}

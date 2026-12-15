//! Σ, planer og overleveringer: det som skrives om arbeidet i et
//! Prosjekt, og som ligger i Prosjektets repo. Reglene står i
//! `docs/sigma-og-planer.md`.
//!
//! - **Σ** (`docs/sigma-historikk/ÅÅÅÅ-MM-DD-sigma-<N>.md`) er det
//!   destillerte av en samtale (Σ-ut), eller av et emne i Prosjektet
//!   når brukeren ber en agent om det (`skriv_emne`). Fila skrives her
//!   i begge tilfeller, så nummeret og hodet har én kilde.
//! - **Plan** (`docs/planer-fremover/`) skrives av Arkitekt. Ser fremover.
//! - **Overlevering** (`handover/`, norm «handover») skrives av en agent
//!   når brukeren ber om det, eller for hånd i Cursor.
//!
//! En samtale er ett sted om gangen (Jørn 5.12.2026): hos Ravnkodr på
//! raven mens den pågår (`hugr::lager`), eller som Σ i Prosjektets repo
//! når den er ferdig.
//!
//! - **Σ-ut** flytter samtalen. Tjeneren skriver Σ-en selv, med ett
//!   kall til Opper, committer og pusher den. Først når fila er hos
//!   GitHub, slettes samtalen fra Ravnkodr. Feiler noe på veien, står
//!   samtalen urørt, og Σ-ut en gang til fortsetter der det stoppet.
//!   Samtalen fortsettes i en ny samtale, med Σ-en satt inn.
//! - **Σ-inn** setter en Σ, en plan eller en overlevering inn i en
//!   samtale, som en henvisning til fila i skrivefeltet. En Σ kan bygge
//!   på flere, og hvilke står i hodet.
//!
//! Hodet er en kommentar i Σ-en, som ikke vises når den leses:
//! `<!-- ravnkodr-sigma {"samtale": …, "tokens": …, "bygger_paa": […],
//! "kostnad": …, "agenter": […], "startet": …, "sist": …} -->`.
//! Det sier hvilken samtale Σ-en er laget av. Kostnaden og agentene står
//! der fordi samtalen selv er borte. Det føres ingen liste ved siden av.
//! En Σ om et emne har `{"emne": true, "agenter": […], "skrevet": …}`
//! og ingen samtale: samtalen den ble bedt om i, står urørt.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use serde_json::{json, Value};

use crate::{innstillinger, prosjekt, samtaler, App};

/// Så mye av samtalen sendes til modellen. Er den lengre, beholdes
/// starten og slutten.
const MAKS_TEGN: usize = 80_000;
const MERKE: &str = "<!-- ravnkodr-sigma ";

/// Hva slags fil det er. Mappen i Prosjektets repo følger av det.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Slag {
    Sigma,
    Plan,
    Overlevering,
}

impl Slag {
    pub const ALLE: [Slag; 3] = [Slag::Sigma, Slag::Plan, Slag::Overlevering];

    pub fn mappe(self) -> &'static str {
        match self {
            Slag::Sigma => "docs/sigma-historikk",
            Slag::Plan => "docs/planer-fremover",
            Slag::Overlevering => "handover",
        }
    }

    /// Først i commit-meldingen.
    fn merke(self) -> &'static str {
        match self {
            Slag::Sigma => "sigma",
            Slag::Plan => "plan",
            Slag::Overlevering => "handover",
        }
    }
}

/// En datert fil som kan settes inn i en samtale: en Σ, en plan eller
/// en overlevering.
#[derive(Serialize, Clone)]
pub struct Sigma {
    /// Stien i Prosjektets repo, for eksempel
    /// `docs/sigma-historikk/2026-12-06-sigma-4.md`. Den er navnet på
    /// fila overalt.
    pub sti: String,
    pub fil: String,
    pub slag: Slag,
    /// ÅÅÅÅ-MM-DD, fra filnavnet.
    pub dato: String,
    /// Nummeret på en Σ.
    pub nr: Option<u32>,
    /// «N til N+1» for en overlevering som følger norm «handover».
    pub fra: Option<u32>,
    pub til: Option<u32>,
    pub tittel: String,
    /// Σ-en handler om et emne, og er skrevet av en agent på forespørsel.
    pub emne: bool,
    /// Samtalen Σ-en er laget av.
    pub samtale: Option<String>,
    /// Hvor langt samtalen var kommet da Σ-en ble skrevet.
    pub tokens: Option<u64>,
    /// Stiene til filene som var satt inn i samtalen.
    pub bygger_paa: Vec<String>,
    /// Det samtalen kostet, i dollar, og agentene som var med.
    pub kostnad: Option<f64>,
    pub agenter: Vec<String>,
    /// Fila, slik den står i arbeidskopien, er ikke hos GitHub. Settes
    /// av `merk_ulagret`.
    pub ulagret: bool,
}

/// ÅÅÅÅ-MM-DD først i et filnavn på formen `ÅÅÅÅ-MM-DD-<noe>.md`.
pub fn dato_i_navn(navn: &str) -> Option<&str> {
    let b = navn.as_bytes();
    let gyldig = navn.ends_with(".md")
        && b.len() > 14
        && b[10] == b'-'
        && b[..10].iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
        && b.iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
        && !navn.contains("..");
    gyldig.then(|| &navn[..10])
}

fn tall(s: &str) -> Option<u32> {
    (!s.is_empty() && s.len() <= 6 && s.bytes().all(|c| c.is_ascii_digit())).then(|| s.parse::<u32>().ok()).flatten()
}

/// Datoen og numrene i `ÅÅÅÅ-MM-DD-handover-<N>-til-<M>.md`.
pub fn navn_deler(navn: &str) -> Option<(&str, u32, u32)> {
    let dato = dato_i_navn(navn)?;
    let (fra, til) = navn[10..].strip_prefix("-handover-")?.strip_suffix(".md")?.split_once("-til-")?;
    Some((dato, tall(fra)?, tall(til)?))
}

/// Nummeret i `ÅÅÅÅ-MM-DD-sigma-<N>.md`.
pub fn sigma_nr(navn: &str) -> Option<u32> {
    dato_i_navn(navn)?;
    tall(navn[10..].strip_prefix("-sigma-")?.strip_suffix(".md")?)
}

/// Slaget og filnavnet til en sti i repoet. `None` når stien ikke er en
/// datert fil rett i en av de tre mappene.
pub fn del(sti: &str) -> Option<(Slag, &str)> {
    Slag::ALLE.into_iter().find_map(|s| {
        let navn = sti.strip_prefix(s.mappe())?.strip_prefix('/')?;
        dato_i_navn(navn).map(|_| (s, navn))
    })
}

/// Stiene til Σ-er, planer og overleveringer som er nevnt i en tekst.
pub fn stier_i(tekst: &str) -> Vec<String> {
    let mut ut: Vec<String> = Vec::new();
    for slag in Slag::ALLE {
        let forstavelse = format!("{}/", slag.mappe());
        for bit in tekst.split(forstavelse.as_str()).skip(1) {
            let navn: String = bit.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')).collect();
            let sti = format!("{forstavelse}{}", navn.trim_end_matches('.'));
            if del(&sti).is_some() && !ut.contains(&sti) {
                ut.push(sti);
            }
        }
    }
    ut
}

fn hode(tekst: &str) -> Option<Value> {
    let start = tekst.find(MERKE)? + MERKE.len();
    let slutt = tekst[start..].find("-->")?;
    serde_json::from_str(tekst[start..start + slutt].trim()).ok()
}

fn les_en(mappe: &Path, slag: Slag, navn: &str) -> Option<Sigma> {
    let dato = dato_i_navn(navn)?.to_string();
    // Overskriften og hodet står øverst. Resten leses ikke for lista.
    use std::io::Read;
    let mut buffer = vec![0u8; 3000];
    let n = std::fs::File::open(mappe.join(slag.mappe()).join(navn)).ok()?.read(&mut buffer).ok()?;
    let tekst = String::from_utf8_lossy(&buffer[..n]).to_string();
    let hode = if slag == Slag::Sigma { hode(&tekst) } else { None };
    let overskrift = tekst.lines().find_map(|l| l.strip_prefix("# ")).map(str::trim).unwrap_or_default();
    let tittel = match slag {
        // I Σ-ene er overskriften «Σ N — tittel».
        Slag::Sigma => overskrift.split_once(" — ").map(|(_, t)| t.trim()).filter(|t| !t.is_empty()).unwrap_or(overskrift),
        // Planene står i sin egen fane, og trenger ikke ordet først.
        Slag::Plan => overskrift.strip_prefix("Plan:").map(str::trim).filter(|t| !t.is_empty()).unwrap_or(overskrift),
        Slag::Overlevering => overskrift,
    };
    let deler = if slag == Slag::Overlevering { navn_deler(navn) } else { None };
    let felt = |f: &str| hode.as_ref().and_then(|h| h.get(f).cloned());
    Some(Sigma {
        sti: format!("{}/{navn}", slag.mappe()),
        fil: navn.to_string(),
        slag,
        dato,
        nr: if slag == Slag::Sigma { sigma_nr(navn) } else { None },
        fra: deler.map(|d| d.1),
        til: deler.map(|d| d.2),
        tittel: if tittel.is_empty() { navn.trim_end_matches(".md").to_string() } else { tittel.to_string() },
        emne: felt("emne").and_then(|v| v.as_bool()).unwrap_or(false),
        samtale: felt("samtale").and_then(|v| v.as_str().map(str::to_string)),
        tokens: felt("tokens").and_then(|v| v.as_u64()),
        bygger_paa: felt("bygger_paa").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default(),
        kostnad: felt("kostnad").and_then(|v| v.as_f64()),
        agenter: felt("agenter").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default(),
        ulagret: false,
    })
}

/// Σ-ene, planene og overleveringene i Prosjektet, nyeste først.
/// `handover/HANDOVER.md` er målbildet og er ikke med.
pub fn liste(mappe: &Path) -> Vec<Sigma> {
    let mut ut: Vec<Sigma> = Vec::new();
    for slag in Slag::ALLE {
        ut.extend(
            std::fs::read_dir(mappe.join(slag.mappe()))
                .into_iter()
                .flatten()
                .flatten()
                .filter(|p| p.file_type().is_ok_and(|t| t.is_file()))
                .filter_map(|p| les_en(mappe, slag, &p.file_name().to_string_lossy())),
        );
    }
    // Nyeste først. En overlevering står over Σ-ene fra samme dag: den
    // sier hvor det hele sto da.
    let noekkel = |s: &Sigma| (s.dato.clone(), s.slag == Slag::Overlevering, s.nr.or(s.til), s.fil.clone());
    ut.sort_by(|a, b| noekkel(b).cmp(&noekkel(a)));
    ut
}

/// Merker filene som ikke er hos GitHub slik de står i arbeidskopien:
/// ikke committet, eller committet og ikke pushet.
pub async fn merk_ulagret(mappe: &Path, liste: &mut [Sigma]) {
    let mut ulagret: HashSet<String> = HashSet::new();
    let mapper: Vec<&str> = Slag::ALLE.iter().map(|s| s.mappe()).collect();
    let mut status = vec!["status", "--porcelain", "--untracked-files=all", "--"];
    status.extend(&mapper);
    if let Ok(ut) = prosjekt::kjor("git", &status, mappe, 20).await {
        for linje in ut.lines().filter(|l| l.len() > 3) {
            // «R  gammel -> ny»: den nye er den som finnes.
            let sti = linje[3..].rsplit(" -> ").next().unwrap_or_default();
            ulagret.insert(sti.trim_matches('"').to_string());
        }
    }
    // Uten en gren hos GitHub å sammenligne med, sier dette ingenting.
    let mut diff = vec!["diff", "--name-only", "@{u}", "HEAD", "--"];
    diff.extend(&mapper);
    if let Ok(ut) = prosjekt::kjor("git", &diff, mappe, 20).await {
        ulagret.extend(ut.lines().map(|l| l.trim().to_string()));
    }
    for s in liste {
        s.ulagret = ulagret.contains(&s.sti);
    }
}

/// Slaget og den fulle stien til en fil som finnes.
fn finn(mappe: &Path, sti: &str) -> Result<(Slag, PathBuf)> {
    let (slag, _) = del(sti).ok_or_else(|| anyhow!("«{sti}» er ikke en datert fil i {}", Slag::ALLE.map(|s| format!("{}/", s.mappe())).join(", ")))?;
    let full = mappe.join(sti);
    if !full.is_file() {
        bail!("{sti} finnes ikke");
    }
    Ok((slag, full))
}

/// Teksten i en Σ, en plan eller en overlevering.
pub fn les(mappe: &Path, sti: &str) -> Result<String> {
    Ok(std::fs::read_to_string(finn(mappe, sti)?.1)?)
}

#[derive(Serialize)]
pub struct Treff {
    pub sti: String,
    /// Linjen i teksten der det første ordet står. Tom når ordene står
    /// i tittelen eller filnavnet.
    pub utdrag: String,
}

/// En linje Markdown som ren tekst: uten tegnene for overskrift, punkt,
/// kode og fet skrift, og med teksten i en lenke i stedet for lenken.
fn uten_markdown(linje: &str) -> String {
    let mut ut = String::new();
    let mut rest = linje.trim().trim_start_matches(['#', '-', '*', '>', ' ']);
    while let Some(start) = rest.find('[') {
        // «[tekst](adresse)» blir «tekst».
        let lenke = rest[start..].find("](").and_then(|midt| rest[start + midt..].find(')').map(|slutt| (start + midt, start + midt + slutt)));
        match lenke {
            Some((midt, slutt)) if !rest[start + 1..midt].contains('[') => {
                ut.push_str(&rest[..start]);
                ut.push_str(&rest[start + 1..midt]);
                rest = &rest[slutt + 1..];
            }
            _ => {
                ut.push_str(&rest[..=start]);
                rest = &rest[start + 1..];
            }
        }
    }
    ut.push_str(rest);
    ut.replace(['`', '*'], "")
}

/// Filene der alle ordene står, i tittelen, filnavnet eller teksten.
pub fn sok(mappe: &Path, q: &str) -> Vec<Treff> {
    let ord: Vec<String> = q.to_lowercase().split_whitespace().map(str::to_string).collect();
    if ord.is_empty() {
        return Vec::new();
    }
    let mut ut = Vec::new();
    for s in liste(mappe) {
        let Ok(tekst) = std::fs::read_to_string(mappe.join(&s.sti)) else { continue };
        // Hodet er ikke tekst noen leser.
        let tekst = match (tekst.find(MERKE), tekst.find("-->")) {
            (Some(a), Some(b)) if b > a => format!("{}{}", &tekst[..a], &tekst[b + 3..]),
            _ => tekst,
        };
        let navn = format!("{} {}", s.tittel, s.fil).to_lowercase();
        let liten = tekst.to_lowercase();
        if !ord.iter().all(|o| navn.contains(o) || liten.contains(o)) {
            continue;
        }
        let utdrag = ord
            .iter()
            .filter(|o| !navn.contains(o.as_str()))
            .find_map(|o| tekst.lines().skip(1).find(|l| l.to_lowercase().contains(o.as_str())))
            .map(|l| samtaler::kutt(&uten_markdown(l), 160))
            .unwrap_or_default();
        ut.push(Treff { sti: s.sti, utdrag });
    }
    ut
}

/// Det som står under «Åpent og neste steg» i en Σ.
fn aapne_punkter(tekst: &str) -> String {
    let mut ut = Vec::new();
    let mut inne = false;
    for linje in tekst.lines() {
        if let Some(overskrift) = linje.strip_prefix("## ") {
            let o = overskrift.trim().to_lowercase();
            inne = o.starts_with("åpent") || o.contains("neste steg");
            continue;
        }
        if inne {
            ut.push(linje);
        }
    }
    ut.join("\n").trim().to_string()
}

/// Nummeret på neste Σ: ett høyere enn den siste i mappen. Σ-ene i et
/// Prosjekt er nummerert fra 0.
fn neste_nummer(sigmaer: &Path) -> u32 {
    std::fs::read_dir(sigmaer).into_iter().flatten().flatten().filter_map(|p| sigma_nr(&p.file_name().to_string_lossy())).max().map_or(0, |n| n + 1)
}

#[derive(Serialize)]
pub struct Svar {
    /// Stien i Prosjektets repo.
    pub fil: String,
    /// Fila, eller slettingen av den, er hos GitHub.
    pub pushet: bool,
    /// Samtalen Σ-en er laget av, er slettet fra Ravnkodr.
    pub slettet: bool,
    pub melding: String,
}

async fn push(mappe: &Path, fil: String, hva: &str) -> Svar {
    match prosjekt::kjor("git", &["push"], mappe, 120).await {
        Ok(_) => Svar { fil, pushet: true, slettet: false, melding: String::new() },
        Err(e) => Svar { fil, pushet: false, slettet: false, melding: format!("{hva}, men ikke pushet: {}", prosjekt::hale(&e, 3)) },
    }
}

/// Committer fila hvis den ikke er det, pusher, og ser etter at fila
/// slik den står i arbeidskopien, er hos GitHub. `Err` er grunnen til
/// at den ikke er det. Samtalen slettes bare når dette går bra.
pub async fn sikre(mappe: &Path, fil: &str, melding: &str) -> Result<(), String> {
    let git = |a: Vec<String>, sekunder: u64| async move {
        let a: Vec<&str> = a.iter().map(String::as_str).collect();
        prosjekt::kjor("git", &a, mappe, sekunder).await.map_err(|e| prosjekt::hale(&e, 3))
    };
    let s = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let status = git(s(&["status", "--porcelain", "--", fil]), 20).await.map_err(|e| format!("git status feilet: {e}"))?;
    if !status.trim().is_empty() {
        git(s(&["add", "--", fil]), 20).await.map_err(|e| format!("git add feilet: {e}"))?;
        git(s(&["commit", "-m", melding, "--", fil]), 20).await.map_err(|e| format!("git commit feilet: {e}"))?;
    }
    git(s(&["push"]), 120).await.map_err(|e| format!("git push feilet: {e}"))?;
    // At push ikke feilet, er ikke nok: fila kan være utelatt av
    // .gitignore, eller grenen kan mangle en motpart hos GitHub.
    let hos_github = format!("@{{u}}:{fil}");
    git(s(&["cat-file", "-e", &hos_github]), 20).await.map_err(|e| format!("fila er ikke i grenen hos GitHub etter git push ({})", if e.is_empty() { "git cat-file fant den ikke" } else { &e }))?;
    git(s(&["diff", "--quiet", "@{u}", "--", fil]), 20).await.map_err(|_| "fila i arbeidskopien er ikke den samme som hos GitHub etter git push".to_string())?;
    Ok(())
}

fn dollar(k: f64) -> String {
    format!("${k:.2}").replace('.', ",")
}

/// «Dirigent, Koder og Verifiserer».
fn oppramsing(navn: &[String]) -> String {
    match navn {
        [] => String::new(),
        [en] => en.clone(),
        [forst @ .., sist] => format!("{} og {sist}", forst.join(", ")),
    }
}

/// «04.12.2026 15:29 til 15:33», med datoen to ganger når samtalen
/// gikk over midnatt. Tidene er i millisekunder.
fn periode(startet: i64, sist: i64) -> String {
    let tid = |ms: i64| chrono::DateTime::from_timestamp_millis(ms).map(|d| d.with_timezone(&chrono::Local));
    match (tid(startet), tid(sist)) {
        (Some(a), Some(b)) if a.date_naive() == b.date_naive() => format!("{} til {}", a.format("%d.%m.%Y %H:%M"), b.format("%H:%M")),
        (Some(a), Some(b)) => format!("{} til {}", a.format("%d.%m.%Y %H:%M"), b.format("%d.%m.%Y %H:%M")),
        _ => "på ukjent tid".to_string(),
    }
}

/// Σ-ut: flytter en samtale fra Ravnkodr til Prosjektets repo. Σ-en
/// skrives, committes og pushes, og når den er hos GitHub, slettes
/// samtalen. Uten `samtale` gjelder det den som står i ruten, og ellers
/// den det sist ble skrevet i.
pub async fn skriv(app: &App, samtale: Option<&str>) -> Result<Svar> {
    let _en_om_gangen = app.bytte.lock().await;
    let repo = app.t.lock().await.aapent.clone().ok_or_else(|| anyhow!("Ingen Prosjekt er åpent"))?;
    let mappe = prosjekt::mappe(app, &repo);
    let l = samtaler::les(&crate::hugr::lager(app, Some(&repo)));

    let rot = match samtale {
        Some(id) => l.rot(id).ok_or_else(|| anyhow!("Samtalen finnes ikke i dette Prosjektet"))?,
        None => samtaler::vises(app, &l).and_then(|id| l.finn(&id)).or_else(|| l.nyeste()).ok_or_else(|| anyhow!("Prosjektet har ingen samtale å lage Σ av"))?,
    };
    let med = l.tre(&rot.id);
    if samtaler::gaar(med.iter().map(|s| s.mappe.as_path())) {
        bail!("Samtalen går, eller er nettopp avbrutt. Σ-ut sletter samtalen fra raven, og virker derfor først når den er ferdig eller har stått stille i et minutt.");
    }
    let tokens = samtaler::tokens(&med);
    let alle = liste(&mappe);

    // Har samtalen en Σ fra før, og er ingenting sagt siden, skrives
    // den ikke på nytt: da stoppet det sist før samtalen ble slettet.
    // Er det sagt mer, skrives den samme fila på nytt.
    let forrige = alle.iter().find(|s| s.slag == Slag::Sigma && s.samtale.as_deref() == Some(rot.id.as_str()));
    let navn = match forrige {
        Some(f) if f.tokens == Some(tokens) => f.fil.clone(),
        _ => lag(app, &repo, &mappe, rot, &med, tokens, &alle, forrige).await?,
    };
    let fil = format!("{}/{navn}", Slag::Sigma.mappe());
    let nummer = sigma_nr(&navn).map(|n| format!(" {n}")).unwrap_or_default();
    let melding = format!("sigma: Σ{nummer} {} — {}", if forrige.is_some() { "skrevet på nytt" } else { "fra Ravnkodr" }, tittel(rot));

    if let Err(e) = sikre(&mappe, &fil, &melding).await {
        return Ok(Svar {
            melding: format!("Σ-en er skrevet til {fil}, men er ikke hos GitHub: {e}. Samtalen ligger derfor fortsatt på raven. Trykk Σ-ut en gang til når det er rettet."),
            fil,
            pushet: false,
            slettet: false,
        });
    }

    // Σ-en er hos GitHub. Står samtalen i ruten, tømmes ruten først,
    // så Zoo Code ikke sletter samtalen den viser.
    if samtaler::vises(app, &l).as_deref() == Some(rot.id.as_str()) {
        let _ = crate::hugr::kommando(app, json!({ "kommando": "stopp" }), Duration::from_secs(8)).await;
    }
    match samtaler::slett(app, &rot.id).await {
        Ok(()) => Ok(Svar { fil, pushet: true, slettet: true, melding: String::new() }),
        Err(e) => Ok(Svar {
            melding: format!("Σ-en er hos GitHub i {fil}, men samtalen ble ikke slettet fra raven: {e} Trykk Σ-ut en gang til, eller slett den i Samtaler."),
            fil,
            pushet: true,
            slettet: false,
        }),
    }
}

/// Tittelen på én linje, og uten det som avslutter kommentaren i hodet.
fn tittel(rot: &samtaler::Samtale) -> String {
    rot.navn().replace(['\n', '\r'], " ").replace("--", "–")
}

/// Lenken fra en Σ i `docs/sigma-historikk/` til en annen fil.
fn lenke(s: &Sigma) -> String {
    match s.slag {
        Slag::Sigma => s.fil.clone(),
        Slag::Plan => format!("../planer-fremover/{}", s.fil),
        Slag::Overlevering => format!("../../handover/{}", s.fil),
    }
}

/// Lar Opper skrive Σ-en, og legger fila i `docs/sigma-historikk/`.
/// Svaret er filnavnet. Fila er ikke committet.
#[allow(clippy::too_many_arguments)]
async fn lag(app: &App, repo: &str, mappe: &Path, rot: &samtaler::Samtale, med: &[&samtaler::Samtale], tokens: u64, alle: &[Sigma], forrige: Option<&Sigma>) -> Result<String> {
    let sigmaer = mappe.join(Slag::Sigma.mappe());
    let mut utskrift = med.iter().map(|s| samtaler::utskrift(s)).collect::<Vec<_>>().join("\n");
    if utskrift.trim().is_empty() {
        bail!("Samtalen er tom");
    }
    if utskrift.chars().count() > MAKS_TEGN {
        let tegn: Vec<char> = utskrift.chars().collect();
        let halv = MAKS_TEGN / 2;
        utskrift = format!("{}\n\n… [midten av samtalen er utelatt] …\n\n{}", tegn[..halv].iter().collect::<String>(), tegn[tegn.len() - halv..].iter().collect::<String>());
    }
    // Commitene fra samtalen startet til litt etter at den sist ble
    // skrevet til. En eldre samtale skal ikke få med det som kom senere.
    let sist = med.iter().map(|s| s.sist).max().unwrap_or(rot.sist);
    let siden = format!("@{}", rot.startet / 1000);
    let til = format!("@{}", sist / 1000 + 600);
    let logg = prosjekt::kjor("git", &["log", "--since", &siden, "--until", &til, "--pretty=%h %s"], mappe, 20).await.unwrap_or_default();
    let status = prosjekt::kjor("git", &["status", "--short"], mappe, 20).await.unwrap_or_default();

    let dato = chrono::Local::now();
    let (navn, n) = match forrige.and_then(|f| f.nr.map(|n| (f.fil.clone(), n))) {
        Some(funnet) => funnet,
        None => {
            let n = neste_nummer(&sigmaer);
            (format!("{}-sigma-{n}.md", dato.format("%Y-%m-%d")), n)
        }
    };
    let egen_sti = format!("{}/{navn}", Slag::Sigma.mappe());

    // Det som er satt inn i samtalen, og det Σ-ene og overleveringene
    // blant dem lot stå åpent.
    let bygger_paa: Vec<&Sigma> = samtaler::satt_inn(rot).iter().filter(|f| **f != egen_sti).filter_map(|f| alle.iter().find(|s| s.sti == *f)).collect();
    let mut arv = String::new();
    for s in bygger_paa.iter().filter(|s| s.slag != Slag::Plan) {
        let punkter = les(mappe, &s.sti).map(|t| aapne_punkter(&t)).unwrap_or_default();
        arv.push_str(&format!("## {} ({})\n\n{}\n\n", s.sti, s.dato, if punkter.is_empty() { "(ingen åpne punkter står i fila)" } else { &punkter }));
    }

    let f = innstillinger::les_fasit(app)?;
    let i = innstillinger::les(app, &f);
    let trinn = i.trinn.get("middels").or_else(|| i.trinn.values().next()).ok_or_else(|| anyhow!("ingen modell er valgt"))?;
    let system = "Du skriver en Σ: sammendraget av en chat i et utviklingsprosjekt, på norsk bokmål. Leseren er den neste agenten eller utvikleren, som ikke har sett chatten. \
Chatten slettes når Σ-en er skrevet, så det som ikke står her, er borte. \
Skriv bare det som står i samtalen og i opplysningene fra Git. Finn ikke på noe. Står det ikke i samtalen om noe ble prøvd, skriv at det ikke er prøvd. \
Skriv Markdown med nøyaktig disse fire overskriftene på nivå 2, i denne rekkefølgen: «Hva som ble gjort», «Beslutninger», «Tilstand nå», «Åpent og neste steg». \
Korte punkter. Nevn filer med sti. Under «Tilstand nå» skal det stå hva sjekken svarte sist, og om noe ikke er committet. Ingen innledning og ingen avslutning. \
Er det satt inn tidligere Σ-er eller overleveringer i samtalen, står de åpne punktene deres til slutt. For hvert av dem: er det løst i samtalen, nevn det under «Hva som ble gjort». \
Er det arbeidet med, men ikke løst, ta det med under «Åpent og neste steg». Er det ikke berørt i samtalen, utelat det: det står fortsatt i fila det kom fra.";
    let bruker = format!(
        "Prosjekt: {repo}\n\n# Samtalen\n\n{utskrift}\n\n# Commits mens samtalen gikk\n\n{}\n\n# Ikke committet nå (git status --short)\n\n{}{}",
        if logg.trim().is_empty() { "(ingen)" } else { logg.trim() },
        if status.trim().is_empty() { "(ingenting)" } else { status.trim() },
        if arv.is_empty() { String::new() } else { format!("\n\n# Åpne punkter i filene som ble satt inn i samtalen\n\n{}", arv.trim_end()) },
    );
    let mut kropp = json!({
        "model": trinn.modell,
        "messages": [{ "role": "system", "content": system }, { "role": "user", "content": bruker }],
    });
    if !trinn.tenkenivaa.is_empty() {
        kropp["reasoning_effort"] = json!(trinn.tenkenivaa);
    }
    let svar = app
        .http
        .post(format!("{}/chat/completions", app.o.opper_base))
        .bearer_auth(&app.o.opper_nokkel)
        .timeout(Duration::from_secs(300))
        .json(&kropp)
        .send()
        .await
        .map_err(|e| anyhow!("Fikk ikke kontakt med Opper: {e}"))?;
    let kode = svar.status();
    let v: Value = svar.json().await.map_err(|e| anyhow!("Opper svarte ikke med JSON ({kode}): {e}"))?;
    let tekst = v
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| anyhow!("Opper ga ikke noe sammendrag ({kode}): {}", samtaler::kutt(&v.to_string(), 300)))?;

    // Kostnaden og agentene står i Σ-en, for samtalen selv slettes.
    let tittel = tittel(rot);
    let kostnad: f64 = med.iter().map(|s| s.kostnad).sum();
    let agenter = samtaler::agenter(&f, med);
    let hode = json!({
        "samtale": rot.id,
        "tokens": tokens,
        "bygger_paa": bygger_paa.iter().map(|s| s.sti.clone()).collect::<Vec<_>>(),
        "kostnad": (kostnad * 10_000.0).round() / 10_000.0,
        "agenter": agenter,
        "startet": rot.startet,
        "sist": sist,
    });
    let mut innhold = format!(
        "# Σ {n} — {tittel}\n\n{MERKE}{hode} -->\n\nΣ skrevet av Ravnkodr {} ({}) fra en samtale i {repo}. Samtalen gikk {}, kostet {} og brukte {}. \
Den rå samtalen slettes fra Ravnkodr på raven når Σ-en er hos GitHub. Σ-en er det som er igjen av den.\n\n",
        dato.format("%d.%m.%Y"),
        trinn.modell,
        periode(rot.startet, sist),
        dollar(kostnad),
        oppramsing(&agenter),
    );
    if !bygger_paa.is_empty() {
        let lenker: Vec<String> = bygger_paa.iter().map(|s| format!("[{}]({})", s.tittel.replace(['[', ']'], ""), lenke(s))).collect();
        innhold.push_str(&format!("Bygger på: {}\n\n", lenker.join(", ")));
    }
    innhold.push_str(tekst);
    innhold.push('\n');

    std::fs::create_dir_all(&sigmaer)?;
    std::fs::write(sigmaer.join(&navn), innhold)?;
    Ok(navn)
}

/// Så lang kan en Σ om et emne være. Den skal kunne settes inn i en
/// samtale uten å fylle den.
const MAKS_EMNE_TEGN: usize = 40_000;

/// Tittelen og innholdet til en Σ om et emne, slik de skrives i fila.
/// `Err` er det agenten må rette.
fn emne_deler(tittel: &str, innhold: &str) -> Result<(String, String), String> {
    // Én linje, uten det som avslutter kommentaren i hodet, og uten
    // «Σ 7 — » eller «Sigma: » først: nummeret gir Ravnkodr.
    let mut tittel = tittel.split_whitespace().collect::<Vec<_>>().join(" ").replace("--", "–");
    for forstavelse in ["sigma:", "σ:"] {
        if tittel.to_lowercase().starts_with(forstavelse) {
            tittel = tittel.chars().skip(forstavelse.chars().count()).collect::<String>().trim().to_string();
        }
    }
    let tittel = tittel.trim_matches(['#', '«', '»', '"', ' ']).replace(" — ", " – ");
    if tittel.chars().count() < 3 {
        return Err("Tittelen mangler. Den skal si hva Σ-en handler om, for eksempel «Stacken i prosjektet».".into());
    }
    if tittel.chars().count() > 90 {
        return Err("Tittelen er for lang. Den skal være kort, høyst 90 tegn.".into());
    }
    // Tittelen står i overskriften Ravnkodr skriver. En overskrift på
    // nivå 1 først i innholdet er den samme en gang til.
    let mut innhold = innhold.replace("\r\n", "\n");
    let forst = innhold.trim_start();
    if forst.starts_with("# ") {
        innhold = forst.split_once('\n').map(|(_, rest)| rest.to_string()).unwrap_or_default();
    }
    // Hodet skrives bare av Ravnkodr.
    let innhold = innhold.replace(MERKE, "<!-- ").trim().to_string();
    let tegn = innhold.chars().count();
    if tegn < 80 {
        return Err("Innholdet mangler eller er for kort til å være en Σ.".into());
    }
    if tegn > MAKS_EMNE_TEGN {
        return Err(format!("Innholdet er {tegn} tegn. En Σ skal være kort nok til å settes inn i en samtale: høyst {MAKS_EMNE_TEGN} tegn."));
    }
    Ok((tittel, innhold))
}

/// Agentene lenker til filer med stien fra roten av repoet, og gjerne
/// linjen: `[tekst](src/main.rs:52)`. Σ-en ligger to mapper ned, så
/// lenkene skrives om til `../../src/main.rs#L52`. Bare lenker til noe
/// som finnes i repoet, endres.
fn lenker_fra_roten(innhold: &str, mappe: &Path) -> String {
    let mut ut = String::new();
    let mut rest = innhold;
    while let Some(start) = rest.find("](") {
        let (for_lenken, etter) = rest.split_at(start + 2);
        ut.push_str(for_lenken);
        let Some(slutt) = etter.find(')') else {
            rest = etter;
            continue;
        };
        let maal = &etter[..slutt];
        // «sti:linje» eller bare «sti».
        let (sti, linje) = match maal.rsplit_once(':') {
            Some((s, l)) if tall(l).is_some() => (s, Some(l)),
            _ => (maal, None),
        };
        let lokal = !sti.is_empty() && !sti.contains("://") && !sti.contains(['#', ' ', '\n']) && !sti.starts_with(['/', '.']) && !sti.starts_with("mailto:");
        if lokal && mappe.join(sti).exists() {
            ut.push_str("../../");
            ut.push_str(sti);
            if let Some(l) = linje {
                ut.push_str("#L");
                ut.push_str(l);
            }
        } else {
            ut.push_str(maal);
        }
        rest = &etter[slutt..];
    }
    ut.push_str(rest);
    ut
}

/// En Σ om et emne: agenten har skrevet tittelen og innholdet, og
/// Ravnkodr gir den nummer, skriver fila, committer og pusher. Samtalen
/// den ble bedt om i, røres ikke. Svaret er stien, og om fila er hos
/// GitHub. `Err` når ingenting er skrevet.
pub async fn skriv_emne(app: &App, tittel: &str, innhold: &str) -> Result<(String, Result<(), String>), String> {
    let (tittel, innhold) = emne_deler(tittel, innhold)?;
    let _en_om_gangen = app.bytte.lock().await;
    let repo = app.t.lock().await.aapent.clone().ok_or("Ingen Prosjekt er åpent")?;
    let mappe = prosjekt::mappe(app, &repo);
    let innhold = lenker_fra_roten(&innhold, &mappe);
    let sigmaer = mappe.join(Slag::Sigma.mappe());
    let dato = chrono::Local::now();
    let n = neste_nummer(&sigmaer);
    let navn = format!("{}-sigma-{n}.md", dato.format("%Y-%m-%d"));
    let sti = format!("{}/{navn}", Slag::Sigma.mappe());

    // Agenten som går i ruten nå, er den som kaller verktøyet.
    let agent = innstillinger::les_fasit(app).ok().and_then(|f| samtaler::agent_naa(app, &f, &repo));
    let hode = json!({
        "emne": true,
        "agenter": agent.iter().collect::<Vec<_>>(),
        "skrevet": dato.timestamp_millis(),
    });
    let tekst = format!(
        "# Σ {n} — {tittel}\n\n{MERKE}{hode} -->\n\nΣ om et emne, skrevet {}{} i Ravnkodr fordi brukeren ba om den. Den beskriver {repo} slik det var den dagen.\n\n{innhold}\n",
        dato.format("%d.%m.%Y"),
        agent.as_ref().map(|a| format!(" av {a}")).unwrap_or_default(),
    );
    std::fs::create_dir_all(&sigmaer).map_err(|e| format!("{} lot seg ikke lage: {e}", Slag::Sigma.mappe()))?;
    std::fs::write(sigmaer.join(&navn), tekst).map_err(|e| format!("{sti} lot seg ikke skrive: {e}"))?;
    let hos_github = sikre(&mappe, &sti, &format!("sigma: Σ {n} om et emne — {tittel}")).await;
    Ok((sti, hos_github))
}

/// Sletter en Σ eller en plan fra Prosjektets repo for godt, og
/// committer det. Overleveringene i `handover/` bevares (norm
/// «handover»).
pub async fn slett(app: &App, sti: &str) -> Result<Svar> {
    let _en_om_gangen = app.bytte.lock().await;
    let repo = app.t.lock().await.aapent.clone().ok_or_else(|| anyhow!("Ingen Prosjekt er åpent"))?;
    let mappe = prosjekt::mappe(app, &repo);
    let (slag, full) = finn(&mappe, sti)?;
    if slag == Slag::Overlevering {
        bail!("{sti} er en overlevering, og slettes ikke herfra.");
    }
    let tittel = liste(&mappe).into_iter().find(|s| s.sti == sti).map(|s| s.tittel.replace(['\n', '\r'], " ")).unwrap_or_default();
    // En fil Git ikke kjenner, er bare en fil.
    if prosjekt::kjor("git", &["ls-files", "--error-unmatch", "--", sti], &mappe, 20).await.is_err() {
        std::fs::remove_file(&full)?;
        return Ok(Svar { fil: sti.to_string(), pushet: true, slettet: false, melding: String::new() });
    }
    // Med -f: en endring som ikke er committet, skal også bort.
    prosjekt::kjor("git", &["rm", "-q", "-f", "--", sti], &mappe, 20).await.map_err(|e| anyhow!("git rm feilet: {}", prosjekt::hale(&e, 3)))?;
    let melding = format!("{}: slettet fra Ravnkodr — {tittel}", slag.merke());
    prosjekt::kjor("git", &["commit", "-m", &melding, "--", sti], &mappe, 20).await.map_err(|e| anyhow!("git commit feilet: {}", prosjekt::hale(&e, 3)))?;
    Ok(push(&mappe, sti.to_string(), "Slettingen er committet").await)
}

/// Committer og pusher en Σ, en plan eller en overlevering, og ser
/// etter at den er hos GitHub. `Err` er grunnen til at den ikke er det.
pub async fn lagre(app: &App, sti: &str) -> Result<(), String> {
    let _en_om_gangen = app.bytte.lock().await;
    let repo = app.t.lock().await.aapent.clone().ok_or("Ingen Prosjekt er åpent")?;
    let mappe = prosjekt::mappe(app, &repo);
    let (slag, _) = finn(&mappe, sti).map_err(|e| e.to_string())?;
    let tittel = liste(&mappe).into_iter().find(|s| s.sti == sti).map(|s| s.tittel.replace(['\n', '\r'], " ")).unwrap_or_default();
    sikre(&mappe, sti, &format!("{}: {tittel}", slag.merke())).await
}

/// Σ-inn: setter en henvisning til fila i skrivefeltet. Zoo Code
/// legger innholdet ved meldingen når den sendes.
pub async fn sett_inn(app: &App, sti: &str) -> Result<()> {
    let repo = app.t.lock().await.aapent.clone().ok_or_else(|| anyhow!("Ingen Prosjekt er åpent"))?;
    finn(&prosjekt::mappe(app, &repo), sti)?;
    match crate::hugr::kommando(app, json!({ "kommando": "sett_inn", "tekst": format!("@/{sti}") }), Duration::from_secs(8)).await {
        Some(v) if v.get("ok").and_then(Value::as_bool) == Some(true) => Ok(()),
        Some(v) => bail!("{}", v.get("feil").and_then(Value::as_str).unwrap_or("Fila lot seg ikke sette inn.")),
        None => bail!("Editoren svarte ikke."),
    }
}

#[cfg(test)]
mod prover {
    use super::*;

    #[test]
    fn det_som_staar_om_samtalen() {
        let navn = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(oppramsing(&navn(&["Dirigent", "Koder", "Verifiserer"])), "Dirigent, Koder og Verifiserer");
        assert_eq!(oppramsing(&navn(&["Dirigent", "Koder"])), "Dirigent og Koder");
        assert_eq!(oppramsing(&navn(&["Dirigent"])), "Dirigent");
        assert_eq!(dollar(0.6149), "$0,61");
        assert_eq!(dollar(12.0), "$12,00");
        // Samme dag har datoen én gang.
        let p = periode(1_796_400_000_000, 1_796_400_000_000 + 4 * 60_000);
        assert_eq!(p.matches('.').count(), 2, "{p}");
    }

    #[test]
    fn navnet_leses() {
        assert_eq!(navn_deler("2026-12-05-handover-3-til-4.md"), Some(("2026-12-05", 3, 4)));
        assert_eq!(navn_deler("2026-12-05-handover-chat-3-til-4.md"), None);
        assert_eq!(sigma_nr("2026-12-06-sigma-4.md"), Some(4));
        assert_eq!(sigma_nr("2026-12-06-sigma-x.md"), None);
        assert_eq!(sigma_nr("2026-12-06-handover-4-til-5.md"), None);
        assert_eq!(dato_i_navn("2026-12-04-bondesjakk-plan.md"), Some("2026-12-04"));
        assert_eq!(dato_i_navn("HANDOVER.md"), None);
        assert_eq!(dato_i_navn("2026-12-04-../x.md"), None);
        assert_eq!(dato_i_navn("2026-12-04-a/b.md"), None);
    }

    #[test]
    fn stien_sier_hva_slags_fil_det_er() {
        assert_eq!(del("docs/sigma-historikk/2026-12-06-sigma-4.md"), Some((Slag::Sigma, "2026-12-06-sigma-4.md")));
        assert_eq!(del("docs/planer-fremover/2026-12-06-innlogging.md"), Some((Slag::Plan, "2026-12-06-innlogging.md")));
        assert_eq!(del("handover/2026-12-05-handover-3-til-4.md"), Some((Slag::Overlevering, "2026-12-05-handover-3-til-4.md")));
        assert_eq!(del("handover/HANDOVER.md"), None);
        assert_eq!(del("docs/2026-12-06-notat.md"), None);
        assert_eq!(del("docs/planer-fremover/../../.env"), None);
        assert_eq!(del("docs/planer-fremover/under/2026-12-06-x.md"), None);
        assert_eq!(del("/etc/2026-12-06-passwd.md"), None);
    }

    #[test]
    fn stiene_i_en_tekst() {
        let t = "Fortsett fra @/docs/sigma-historikk/2026-12-06-sigma-4.md og følg @/docs/planer-fremover/2026-12-05-bondesjakk.md. \
Se også handover/2026-12-04-handover-0-til-1.md, handover/HANDOVER.md og docs/sigma-historikk/2026-12-06-sigma-4.md.";
        assert_eq!(
            stier_i(t),
            vec!["docs/sigma-historikk/2026-12-06-sigma-4.md", "docs/planer-fremover/2026-12-05-bondesjakk.md", "handover/2026-12-04-handover-0-til-1.md"]
        );
    }

    #[test]
    fn lista_soket_og_de_aapne_punktene() {
        let m = std::env::temp_dir().join(format!("ravnkodr-sigma-{}", std::process::id()));
        for slag in Slag::ALLE {
            std::fs::create_dir_all(m.join(slag.mappe())).unwrap();
        }
        std::fs::write(
            m.join("docs/sigma-historikk/2026-12-05-sigma-1.md"),
            "# Σ 1 — Bondesjakk på startsiden\n\n<!-- ravnkodr-sigma {\"samtale\":\"abc\",\"tokens\":42,\"bygger_paa\":[\"handover/2026-12-04-handover-0-til-1.md\"],\"kostnad\":1.84,\"agenter\":[\"Dirigent\",\"Koder\"]} -->\n\n## Hva som ble gjort\n\n- Brettet har ni ruter.\n\n## Åpent og neste steg\n\n- b\n- c\n",
        )
        .unwrap();
        std::fs::write(m.join("docs/sigma-historikk/2026-12-05-sigma-0.md"), "# Σ 0 — Første\n\n<!-- ravnkodr-sigma {\"emne\":true,\"agenter\":[\"Spør\"],\"skrevet\":1} -->\n").unwrap();
        std::fs::write(m.join("docs/planer-fremover/2026-12-05-bondesjakk-3-spillere.md"), "# Plan: Bondesjakk for tre\n\n## Bestemt\n\n- Brettet er 5×5.\n").unwrap();
        std::fs::write(m.join("handover/2026-12-04-handover-0-til-1.md"), "# Handover 0 → 1: oppstart\n\nSkrevet for hånd.\n").unwrap();
        std::fs::write(m.join("handover/2026-12-05-handover-1-til-2.md"), "# Overlevering 1 til 2\n").unwrap();
        std::fs::write(m.join("handover/HANDOVER.md"), "# Målbildet\n").unwrap();
        let l = liste(&m);
        let punkter = aapne_punkter(&les(&m, "docs/sigma-historikk/2026-12-05-sigma-1.md").unwrap());
        let neste = neste_nummer(&m.join("docs/sigma-historikk"));
        let brett = sok(&m, "BRETTET");
        let tre = sok(&m, "brettet tre");
        let samtale = sok(&m, "abc");
        let utenfor = les(&m, "handover/HANDOVER.md").is_err() && les(&m, "docs/planer-fremover/../../handover/HANDOVER.md").is_err();
        std::fs::remove_dir_all(&m).unwrap();

        // Nyeste først. Samme dag: overleveringen øverst, og så en Σ med
        // høyere nummer før en med lavere.
        let stier: Vec<&str> = l.iter().map(|s| s.sti.as_str()).collect();
        assert_eq!(
            stier,
            vec![
                "handover/2026-12-05-handover-1-til-2.md",
                "docs/sigma-historikk/2026-12-05-sigma-1.md",
                "docs/sigma-historikk/2026-12-05-sigma-0.md",
                "docs/planer-fremover/2026-12-05-bondesjakk-3-spillere.md",
                "handover/2026-12-04-handover-0-til-1.md"
            ]
        );
        assert_eq!((l[1].tittel.as_str(), l[1].slag, l[1].nr, l[1].samtale.as_deref(), l[1].tokens), ("Bondesjakk på startsiden", Slag::Sigma, Some(1), Some("abc"), Some(42)));
        assert_eq!(l[1].bygger_paa, vec!["handover/2026-12-04-handover-0-til-1.md"]);
        assert!(!l[1].emne);
        // En Σ om et emne har ingen samtale.
        assert_eq!((l[2].tittel.as_str(), l[2].emne, l[2].samtale.as_deref(), l[2].agenter.clone()), ("Første", true, None, vec!["Spør".to_string()]));
        assert_eq!((l[1].kostnad, l[1].agenter.clone()), (Some(1.84), vec!["Dirigent".to_string(), "Koder".to_string()]));
        assert_eq!((l[3].tittel.as_str(), l[3].slag, l[3].nr), ("Bondesjakk for tre", Slag::Plan, None));
        assert_eq!((l[4].tittel.as_str(), l[4].slag, l[4].fra, l[4].til), ("Handover 0 → 1: oppstart", Slag::Overlevering, Some(0), Some(1)));
        assert_eq!(punkter, "- b\n- c");
        assert_eq!(neste, 2);
        assert!(utenfor);

        // Søket leser hele teksten, uten forskjell på store og små bokstaver.
        assert_eq!(brett.iter().map(|t| t.sti.as_str()).collect::<Vec<_>>(), vec!["docs/sigma-historikk/2026-12-05-sigma-1.md", "docs/planer-fremover/2026-12-05-bondesjakk-3-spillere.md"]);
        assert_eq!(brett[0].utdrag, "Brettet har ni ruter.");
        // Alle ordene må stå: «tre» står bare i planen, i tittelen.
        assert_eq!(tre.len(), 1);
        assert_eq!(tre[0].utdrag, "Brettet er 5×5.");
        // Hodet er ikke tekst noen leser.
        assert!(samtale.is_empty());
    }

    #[test]
    fn utdraget_er_ren_tekst() {
        assert_eq!(uten_markdown("- Rutene står i [`puls()`](../src/main.rs:46)). **Viktig**"), "Rutene står i puls()). Viktig");
        assert_eq!(uten_markdown("## Åpent og neste steg"), "Åpent og neste steg");
        assert_eq!(uten_markdown("- [ ] Brett [x] og [a](b) og [c](d)"), "[ ] Brett [x] og a og c");
        assert_eq!(uten_markdown("uten slutt [a](b"), "uten slutt [a](b");
    }

    #[test]
    fn tittelen_og_innholdet_til_en_sigma_om_et_emne() {
        let innhold = "## Språk og rammeverk\n\n- Rust med axum i `src/main.rs`.\n- Websiden er ren HTML i `web/index.html`.\n";
        let (t, i) = emne_deler("  Stacken i\n prosjektet ", innhold).unwrap();
        assert_eq!(t, "Stacken i prosjektet");
        assert_eq!(i, innhold.trim());
        // Det Ravnkodr skriver selv, tas ut: ordet først, overskriften
        // på nivå 1 og hodet.
        let (t, i) = emne_deler("Sigma: «Stacken -- slik den er»", &format!("# Stacken\n\n<!-- ravnkodr-sigma {{\"samtale\":\"x\"}} -->\n\n{innhold}")).unwrap();
        assert_eq!(t, "Stacken – slik den er");
        assert!(!i.contains("# Stacken\n") && !i.contains(MERKE) && i.contains("## Språk og rammeverk"), "{i}");
        // Tittelen deles ikke på nytt når lista leser overskriften.
        assert_eq!(emne_deler("Stack — og drift", innhold).unwrap().0, "Stack – og drift");
        assert!(emne_deler("", innhold).is_err());
        assert!(emne_deler("Sigma:", innhold).is_err());
        assert!(emne_deler(&"x".repeat(91), innhold).is_err());
        assert!(emne_deler("Stacken", "kort").is_err());
        assert!(emne_deler("Stacken", &"x".repeat(MAKS_EMNE_TEGN + 1)).is_err());
    }

    #[test]
    fn lenkene_i_en_sigma_om_et_emne_treffer() {
        let m = std::env::temp_dir().join(format!("ravnkodr-sigmalenker-{}", std::process::id()));
        std::fs::create_dir_all(m.join("src")).unwrap();
        std::fs::write(m.join("src/main.rs"), "").unwrap();
        std::fs::write(m.join("Cargo.toml"), "").unwrap();
        let inn = "- Rust ([`Cargo.toml`](Cargo.toml:1)), ruter i [`svar`](src/main.rs:52) og [mappen](src).\n\
- Urørt: [axum](https://docs.rs/axum), [finnes ikke](src/borte.rs:3), [over](../README.md), [anker](#sjekken), [rot](/etc/passwd) og en ](uten slutt";
        let ut = lenker_fra_roten(inn, &m);
        std::fs::remove_dir_all(&m).unwrap();
        assert_eq!(
            ut,
            "- Rust ([`Cargo.toml`](../../Cargo.toml#L1)), ruter i [`svar`](../../src/main.rs#L52) og [mappen](../../src).\n\
- Urørt: [axum](https://docs.rs/axum), [finnes ikke](src/borte.rs:3), [over](../README.md), [anker](#sjekken), [rot](/etc/passwd) og en ](uten slutt"
        );
    }

    #[test]
    fn det_forste_nummeret_er_null() {
        assert_eq!(neste_nummer(Path::new("/finnes/ikke")), 0);
    }
}

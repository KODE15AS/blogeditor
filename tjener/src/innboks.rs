//! Filene brukeren laster opp til samtalen: dokumenter, PDF-er og
//! bilder.
//!
//! De ligger hos Ravnkodr, i `data/innboks/<prosjekt>/<id>/`, og ikke i
//! Prosjektets repo. Agentene leser dem derfra. En fil kommer inn i
//! repoet først når brukeren ber en agent om å legge den der.
//!
//! Knappen i Zoo Code som tar bilder, er skjult i det blanke UI-et
//! (`hugr/blankt-ui.py`): den åpner fildialogen til VS Code, som ikke
//! kan lukkes. All opplasting går derfor herfra, som i Cadifai og
//! Studio.
//!
//! Word-dokumenter og PDF-er får en tekstutgave i Markdown ved siden
//! av originalen, så alle agentene leser det samme uansett modell.
//! Grepene for PDF er Cadifais (`arbeidsflate/dok/cdfy_dok`):
//!
//! - Filtypen kjennes igjen på innholdet, ikke på endelsen.
//! - PDF går gjennom poppler-kommandoene, med en frist på hver.
//! - En side uten tekstlag er en skann. Den blir et bilde av siden, som
//!   agenten leser selv. Cadifai leser slike sider med tesseract, for å
//!   finne tall i tabeller. Her er leseren en modell som ser bilder.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{prosjekt, App};

/// Den største fila som tas imot. Skannede PDF-er er gjerne 10 til 20 MB.
pub const MAKS_BYTES: usize = 50 * 1024 * 1024;
/// En kommando som henger, skal ikke holde opplastingen oppe.
const FRIST_SEK: u64 = 120;
/// En side med færre tegn enn dette har ikke noe tekstlag å snakke om.
const MIN_TEGN_PAA_SIDE: usize = 40;
/// Så mange sider uten tekstlag blir til bilder. Resten nevnes.
const MAKS_SIDEBILDER: usize = 40;
/// Oppløsningen på bildene av sidene. En A4-side blir 1240 × 1754
/// piksler: nok til å lese liten skrift i en skann, og godt under det
/// Zoo Code gir til modellen.
const SIDEBILDE_DPI: &str = "150";
/// Zoo Code gir ikke større bilder enn dette til modellen.
const MAKS_BILDE_BYTES: usize = 5 * 1024 * 1024;

const OM: &str = "om.json";

/// Det Ravnkodr vet om en fil som er lastet opp. Ligger som `om.json`
/// i mappen til fila.
#[derive(Clone, Serialize, Deserialize)]
pub struct Fil {
    /// Navnet på mappen: «ÅÅÅÅMMDD-TTMMSS-stamme».
    pub id: String,
    /// Navnet fila hadde hos brukeren.
    pub navn: String,
    /// Navnet originalen har i mappen.
    pub fil: String,
    /// pdf, dokument, bilde, tekst eller annet
    pub slag: String,
    /// Tekstutgaven i mappen, når Ravnkodr har laget en.
    pub tekst: Option<String>,
    pub bytes: usize,
    /// «ÅÅÅÅ-MM-DD TT:MM»
    pub tid: String,
    /// Det brukeren og agenten bør vite om fila.
    pub merknad: String,
    /// Sidene i en PDF.
    pub sider: Option<usize>,
    /// Sidene som ble til bilder, fordi de mangler tekstlag.
    pub sidebilder: usize,
    /// Fila agenten skal lese: tekstutgaven når den finnes, ellers
    /// originalen. Hele stien, slik den er både i Ravnkodr og på raven.
    #[serde(default)]
    pub sti: String,
}

pub fn mappe(app: &App, mappenavn: &str) -> PathBuf {
    app.o.data.join("innboks").join(mappenavn)
}

/// Er navnet en mappe dette verktøyet har laget? Stopper også stier ut
/// av innboksen.
pub fn gyldig_id(id: &str) -> bool {
    let b = id.as_bytes();
    (17..=100).contains(&b.len())
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'-'
        && b[9..15].iter().all(u8::is_ascii_digit)
        && b[15] == b'-'
        && b[16..].iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// Navnet uten endelse, slik det skrives i en sti: små bokstaver, tall
/// og bindestrek. Da trenger ingen å sette stien i anførselstegn.
fn stamme(navn: &str) -> String {
    let uten = match navn.rfind('.') {
        Some(i) if i > 0 && navn.len() - i <= 9 => &navn[..i],
        _ => navn,
    };
    let mut ut = String::new();
    for c in uten.to_lowercase().chars() {
        match c {
            'a'..='z' | '0'..='9' => ut.push(c),
            'æ' => ut.push_str("ae"),
            'ø' | 'ö' => ut.push('o'),
            'å' => ut.push_str("aa"),
            'ä' => ut.push('a'),
            'é' | 'è' => ut.push('e'),
            'ü' => ut.push('u'),
            _ if !ut.ends_with('-') => ut.push('-'),
            _ => {}
        }
    }
    let ut: String = ut.trim_matches('-').chars().take(60).collect();
    let ut = ut.trim_matches('-').to_string();
    if ut.is_empty() {
        "fil".into()
    } else {
        ut
    }
}

/// Endelsen med små bokstaver, uten punktum. Tom når navnet ikke har en.
fn endelse(navn: &str) -> String {
    match navn.rfind('.') {
        Some(i) if i > 0 => {
            let e = &navn[i + 1..];
            if (1..=8).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric()) {
                e.to_ascii_lowercase()
            } else {
                String::new()
            }
        }
        _ => String::new(),
    }
}

/// Bildene Zoo Code gir til modellen, kjent igjen på innholdet.
fn bilde(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if data.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        Some("gif")
    } else if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP".as_slice()) {
        Some("webp")
    } else {
        None
    }
}

#[derive(Debug, PartialEq)]
enum Slag {
    Pdf,
    /// Leses av pandoc, med dette formatet.
    Dokument(&'static str),
    /// Endelsen fila skal ha.
    Bilde(&'static str),
    Tekst,
    /// Lagres som den er. Grunnen står i merknaden.
    Annet(String),
    /// Tas ikke imot: agentene kan ikke lese fila, og grunnen sier hva
    /// brukeren kan gjøre.
    Avvist(String),
}

/// Kjenner igjen filtypen på innholdet. Endelsen brukes bare til å
/// skille formatene som deler beholder (ZIP), og til å gi en bedre
/// grunn når innholdet ikke er det navnet sier.
fn kjenn_igjen(data: &[u8], navn: &str) -> Slag {
    let endelse = endelse(navn);
    let hode = &data[..data.len().min(1024)];
    let start: &[u8] = {
        let hopp = hode.iter().take_while(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0 | 0x0c | 0xef | 0xbb | 0xbf)).count();
        &hode[hopp..]
    };
    if start.starts_with(b"%PDF-") {
        return Slag::Pdf;
    }
    if let Some(e) = bilde(data) {
        return Slag::Bilde(e);
    }
    if data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06") {
        return match endelse.as_str() {
            "docx" => Slag::Dokument("docx"),
            "odt" => Slag::Dokument("odt"),
            "epub" => Slag::Dokument("epub"),
            "xlsx" | "pptx" => Slag::Annet(format!("Ravnkodr lager ikke tekstutgave av .{endelse}. Agenten får originalen.")),
            _ => Slag::Annet("ZIP-fil. Ravnkodr pakker den ikke ut.".into()),
        };
    }
    // OLE2 er beholderen til eldre Office.
    if data.starts_with(b"\xd0\xcf\x11\xe0") {
        return Slag::Avvist("er i et eldre Office-format (.doc, .xls eller .ppt), som agentene ikke leser. Lagre fila som .docx, .xlsx eller PDF, og last den opp på nytt.".into());
    }
    if data.get(4..8) == Some(b"ftyp".as_slice()) && matches!(endelse.as_str(), "heic" | "heif" | "avif") {
        return Slag::Avvist("er et bilde i HEIC, som agentene ikke leser. Lagre bildet som JPG eller PNG, og last det opp på nytt.".into());
    }
    if endelse == "pdf" {
        return Slag::Avvist(if start.starts_with(b"<") {
            "heter .pdf, men er en nettside. Det skjer når nedlastingen ga en feilside i stedet for dokumentet. Hent dokumentet på nytt.".into()
        } else {
            "heter .pdf, men innholdet er ikke en PDF.".into()
        });
    }
    if endelse == "rtf" && start.starts_with(b"{\\rtf") {
        return Slag::Dokument("rtf");
    }
    if !data.contains(&0) && std::str::from_utf8(data).is_ok() {
        return Slag::Tekst;
    }
    Slag::Annet("Ukjent filtype. Ravnkodr lager ikke tekstutgave av den.".into())
}

async fn kjor(program: &str, argumenter: &[&str], mappe: &Path) -> Result<String> {
    prosjekt::kjor(program, argumenter, mappe, FRIST_SEK).await.map_err(|e| {
        let siste = e.trim().lines().last().unwrap_or("ukjent feil").to_string();
        anyhow!("{program}: {siste}")
    })
}

/// Det `pdfinfo` sier: antall sider, og om PDF-en er kryptert.
fn les_pdfinfo(tekst: &str) -> (Option<usize>, bool) {
    let felt = |navn: &str| tekst.lines().find_map(|l| l.strip_prefix(navn)).map(|v| v.trim().to_string());
    (felt("Pages:").and_then(|v| v.parse().ok()), felt("Encrypted:").is_some_and(|v| v.starts_with("yes")))
}

/// Teksten `pdftotext` skriver, delt i sider. Sidene skilles av
/// sideskift, og den siste siden har også ett etter seg.
fn del_i_sider(tekst: &str) -> Vec<&str> {
    let mut sider: Vec<&str> = tekst.split('\x0c').collect();
    if sider.last().is_some_and(|s| s.trim().is_empty()) {
        sider.pop();
    }
    sider
}

/// Teksten på en side slik den skrives i tekstutgaven. `pdftotext
/// -layout` fyller avstanden mellom avsnittene med tomme linjer. Én
/// holder.
fn rydd_side(tekst: &str) -> String {
    let mut ut = String::new();
    let mut tom = true;
    for linje in tekst.lines().map(str::trim_end) {
        if linje.is_empty() {
            if !tom {
                ut.push('\n');
            }
            tom = true;
        } else {
            ut.push_str(linje);
            ut.push('\n');
            tom = false;
        }
    }
    ut.trim_end().to_string()
}

fn har_tekstlag(side: &str) -> bool {
    side.chars().filter(|c| !c.is_whitespace()).count() >= MIN_TEGN_PAA_SIDE
}

struct Tekstutgave {
    markdown: String,
    merknad: String,
    sider: Option<usize>,
    sidebilder: usize,
}

/// Tekstutgaven av en PDF: teksten side for side, og et bilde av hver
/// side som mangler tekstlag.
async fn les_pdf(mappe: &Path, fil: &str, navn: &str) -> Result<Tekstutgave> {
    let (sider, kryptert) = les_pdfinfo(&kjor("pdfinfo", &[fil], mappe).await?);
    let antall = sider.ok_or_else(|| anyhow!("pdfinfo oppga ikke antall sider"))?;
    // En kryptert PDF kan ofte leses likevel. Da sier poppler fra selv
    // når den ikke får lov.
    kjor("pdftotext", &["-layout", "-enc", "UTF-8", fil, "tekst.txt"], mappe).await.map_err(|e| {
        if kryptert {
            anyhow!("PDF-en er kryptert, og lar seg ikke lese uten passord")
        } else {
            e
        }
    })?;
    let raa = tokio::fs::read_to_string(mappe.join("tekst.txt")).await.unwrap_or_default();
    let _ = tokio::fs::remove_file(mappe.join("tekst.txt")).await;
    let tekster = del_i_sider(&raa);

    let mut ut = format!(
        "# {navn}\n\nTekstutgaven av «{navn}», laget av Ravnkodr med pdftotext. {antall} {}. Originalen ligger i samme mappe: `{fil}`.\n",
        if antall == 1 { "side" } else { "sider" }
    );
    let mut uten: Vec<usize> = Vec::new();
    let mut bilder = 0usize;
    for nr in 1..=antall {
        let tekst = tekster.get(nr - 1).copied().unwrap_or_default();
        ut.push_str(&format!("\n## Side {nr}\n\n"));
        if har_tekstlag(tekst) {
            // Linjene står som i PDF-en, så tabeller holder kolonnene.
            ut.push_str("```text\n");
            ut.push_str(&rydd_side(tekst));
            ut.push_str("\n```\n");
            continue;
        }
        uten.push(nr);
        if bilder >= MAKS_SIDEBILDER {
            ut.push_str("Siden har ikke tekst i PDF-en, og det er ikke laget bilde av den. Be brukeren om siden som eget bilde hvis du trenger den.\n");
            continue;
        }
        let stamme = format!("sider/side-{nr:03}");
        tokio::fs::create_dir_all(mappe.join("sider")).await?;
        let n = nr.to_string();
        match kjor("pdftoppm", &["-f", &n, "-l", &n, "-r", SIDEBILDE_DPI, "-png", "-singlefile", fil, &stamme], mappe).await {
            Ok(_) => {
                bilder += 1;
                ut.push_str(&format!(
                    "Siden har ikke tekst i PDF-en: den er et bilde, for eksempel en skann eller en tegning. Les bildet av siden: `{}`\n",
                    mappe.join(format!("{stamme}.png")).display()
                ));
            }
            Err(e) => ut.push_str(&format!("Siden har ikke tekst i PDF-en, og bildet av den lot seg ikke lage ({e}).\n")),
        }
    }
    let merknad = if uten.is_empty() {
        String::new()
    } else if uten.len() == antall {
        format!("Ingen av sidene har tekst: PDF-en er trolig skannet. Agenten leser {} som bilder.", if bilder == antall { "sidene".to_string() } else { format!("de {bilder} første") })
    } else {
        format!("{} av {antall} sider har ikke tekst, og leses som bilder.", uten.len())
    };
    Ok(Tekstutgave { markdown: ut, merknad, sider: Some(antall), sidebilder: bilder })
}

/// Tekstutgaven av et Word-dokument eller lignende, laget av pandoc.
/// Bildene i dokumentet legges i `bilder/`.
async fn les_dokument(mappe: &Path, fil: &str, navn: &str, format: &str) -> Result<Tekstutgave> {
    kjor("pandoc", &["-f", format, "-t", "gfm", "--wrap=none", "--extract-media=bilder", "-o", "tekst.md", fil], mappe).await?;
    let kropp = tokio::fs::read_to_string(mappe.join("tekst.md")).await?;
    let _ = tokio::fs::remove_file(mappe.join("tekst.md")).await;
    let har_bilder = mappe.join("bilder").is_dir();
    let mut ut = format!("<!-- Tekstutgaven av «{navn}», laget av Ravnkodr med pandoc. Originalen ligger i samme mappe: {fil}.");
    if har_bilder {
        ut.push_str(&format!(" Bildene i dokumentet ligger i {}.", mappe.join("bilder").display()));
    }
    ut.push_str(" -->\n\n");
    ut.push_str(&kropp);
    Ok(Tekstutgave { markdown: ut, merknad: String::new(), sider: None, sidebilder: 0 })
}

fn storrelse(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0).replace('.', ",")
    } else {
        format!("{} kB", bytes.div_ceil(1024))
    }
}

/// Tar imot en fil til Prosjektet som er åpent, og lager tekstutgaven.
pub async fn ta_imot(app: &App, navn: &str, data: &[u8]) -> Result<Fil> {
    let mappenavn = app.t.lock().await.aapent.clone().ok_or_else(|| anyhow!("Ingen Prosjekt er åpent."))?;
    // Bare siste ledd av stien, uten styretegn.
    let navn: String = navn.rsplit(['/', '\\']).next().unwrap_or_default().chars().filter(|c| !c.is_control()).collect();
    let navn = navn.trim().to_string();
    if navn.is_empty() || navn.starts_with('.') {
        bail!("Fila har ikke noe brukbart navn.");
    }
    if data.is_empty() {
        bail!("«{navn}» er tom.");
    }
    if data.len() > MAKS_BYTES {
        bail!("«{navn}» er {}. Ravnkodr tar imot filer opp til {}.", storrelse(data.len()), storrelse(MAKS_BYTES));
    }

    let slag = kjenn_igjen(data, &navn);
    if let Slag::Avvist(grunn) = &slag {
        bail!("«{navn}» {grunn}");
    }
    let stamme = stamme(&navn);
    // Et bilde får endelsen innholdet sier, så Zoo Code kjenner det igjen.
    let ende = match &slag {
        Slag::Pdf => "pdf".to_string(),
        Slag::Bilde(e) => e.to_string(),
        _ => endelse(&navn),
    };
    let fil = if ende.is_empty() { stamme.clone() } else { format!("{stamme}.{ende}") };
    // `om.json` er Ravnkodrs egen fil i mappen.
    let fil = if fil == OM { "om-fil.json".to_string() } else { fil };

    let rot = mappe(app, &mappenavn);
    let naa = chrono::Local::now();
    let grunn = format!("{}-{stamme}", naa.format("%Y%m%d-%H%M%S"));
    let mut id = grunn.clone();
    let mut nr = 1;
    while rot.join(&id).exists() {
        nr += 1;
        id = format!("{grunn}-{nr}");
    }
    let m = rot.join(&id);
    tokio::fs::create_dir_all(&m).await?;
    tokio::fs::write(m.join(&fil), data).await?;

    let mut om = Fil {
        id,
        navn: navn.clone(),
        fil: fil.clone(),
        slag: String::new(),
        tekst: None,
        bytes: data.len(),
        tid: naa.format("%Y-%m-%d %H:%M").to_string(),
        merknad: String::new(),
        sider: None,
        sidebilder: 0,
        sti: String::new(),
    };
    let laget = match &slag {
        Slag::Pdf => {
            om.slag = "pdf".into();
            Some(les_pdf(&m, &fil, &navn).await)
        }
        Slag::Dokument(format) => {
            om.slag = "dokument".into();
            Some(les_dokument(&m, &fil, &navn, format).await)
        }
        Slag::Bilde(_) => {
            om.slag = "bilde".into();
            if data.len() > MAKS_BILDE_BYTES {
                om.merknad = format!("Bildet er {}. Zoo Code gir ikke bilder over {} til modellen. Gjør det mindre, og last det opp på nytt.", storrelse(data.len()), storrelse(MAKS_BILDE_BYTES));
            }
            None
        }
        Slag::Tekst => {
            om.slag = "tekst".into();
            None
        }
        Slag::Annet(grunn) => {
            om.slag = "annet".into();
            om.merknad = grunn.clone();
            None
        }
        Slag::Avvist(_) => unreachable!("avvist over"),
    };
    match laget {
        Some(Ok(t)) => {
            let tekstfil = format!("{stamme}.md");
            tokio::fs::write(m.join(&tekstfil), t.markdown).await?;
            om.tekst = Some(tekstfil);
            om.merknad = t.merknad;
            om.sider = t.sider;
            om.sidebilder = t.sidebilder;
        }
        // Originalen ligger der uansett. Brukeren får vite hvorfor
        // tekstutgaven mangler.
        Some(Err(e)) => om.merknad = format!("Tekstutgaven lot seg ikke lage: {e}. Agenten får originalen."),
        None => {}
    }
    tokio::fs::write(m.join(OM), serde_json::to_string_pretty(&om)? + "\n").await?;
    om.sti = m.join(om.tekst.as_deref().unwrap_or(&om.fil)).display().to_string();
    Ok(om)
}

fn les_om(app: &App, mappenavn: &str, id: &str) -> Option<Fil> {
    let m = mappe(app, mappenavn).join(id);
    let mut om: Fil = serde_json::from_str(&std::fs::read_to_string(m.join(OM)).ok()?).ok()?;
    om.id = id.to_string();
    om.sti = m.join(om.tekst.as_deref().unwrap_or(&om.fil)).display().to_string();
    Some(om)
}

/// Filene som er lastet opp til et Prosjekt, de nyeste først.
pub fn liste(app: &App, mappenavn: &str) -> Vec<Fil> {
    let Ok(poster) = std::fs::read_dir(mappe(app, mappenavn)) else { return Vec::new() };
    let mut ider: Vec<String> = poster.flatten().map(|p| p.file_name().to_string_lossy().to_string()).filter(|n| gyldig_id(n)).collect();
    ider.sort();
    ider.reverse();
    ider.iter().filter_map(|id| les_om(app, mappenavn, id)).collect()
}

async fn aapent(app: &App) -> Result<String> {
    app.t.lock().await.aapent.clone().ok_or_else(|| anyhow!("Ingen Prosjekt er åpent."))
}

fn finn(app: &App, mappenavn: &str, id: &str) -> Result<Fil> {
    if !gyldig_id(id) {
        bail!("Fant ikke fila.");
    }
    les_om(app, mappenavn, id).ok_or_else(|| anyhow!("Fant ikke fila."))
}

/// Linjen som settes inn i skrivefeltet. Reglene til agentene
/// (`hugr/regler/felles/00-ravnkodr.md`) sier hva den betyr.
pub fn henvisning(om: &Fil) -> String {
    if om.tekst.is_some() {
        format!("Vedlagt fil: {} (tekstutgaven av «{}»)\n", om.sti, om.navn)
    } else {
        format!("Vedlagt fil: {}\n", om.sti)
    }
}

/// Setter henvisningen til fila inn i skrivefeltet. Den sendes ikke.
pub async fn sett_inn(app: &App, id: &str) -> Result<()> {
    let om = finn(app, &aapent(app).await?, id)?;
    match crate::hugr::kommando(app, json!({ "kommando": "sett_inn", "tekst": henvisning(&om) }), std::time::Duration::from_secs(8)).await {
        Some(v) if v.get("ok").and_then(Value::as_bool) == Some(true) => Ok(()),
        Some(v) => bail!("{}", v.get("feil").and_then(Value::as_str).unwrap_or("Fila lot seg ikke sette inn.")),
        None => bail!("Editoren svarte ikke."),
    }
}

pub async fn slett(app: &App, id: &str) -> Result<()> {
    let mappenavn = aapent(app).await?;
    finn(app, &mappenavn, id)?;
    tokio::fs::remove_dir_all(mappe(app, &mappenavn).join(id)).await?;
    Ok(())
}

/// Originalen eller tekstutgaven, til nettleseren. Bare de to filene
/// `om.json` nevner, kan hentes.
pub async fn hent(app: &App, id: &str, fil: &str) -> Result<(Vec<u8>, &'static str, bool)> {
    let mappenavn = aapent(app).await?;
    let om = finn(app, &mappenavn, id)?;
    let er_tekstutgaven = om.tekst.as_deref() == Some(fil);
    if fil != om.fil && !er_tekstutgaven {
        bail!("Fant ikke fila.");
    }
    let bytes = tokio::fs::read(mappe(app, &mappenavn).join(id).join(fil)).await.map_err(|_| anyhow!("Fant ikke fila."))?;
    // Bare det som er trygt å vise i nettleseren, vises der. Resten
    // lastes ned: en opplastet nettside skal aldri kjøre som Ravnkodr.
    let (innholdstype, vises) = if er_tekstutgaven || om.slag == "tekst" {
        ("text/plain; charset=utf-8", true)
    } else {
        match (om.slag.as_str(), endelse(&om.fil).as_str()) {
            ("pdf", _) => ("application/pdf", true),
            ("bilde", "png") => ("image/png", true),
            ("bilde", "jpg") => ("image/jpeg", true),
            ("bilde", "gif") => ("image/gif", true),
            ("bilde", "webp") => ("image/webp", true),
            _ => ("application/octet-stream", false),
        }
    };
    Ok((bytes, innholdstype, vises))
}

#[cfg(test)]
mod prover {
    use super::*;

    #[test]
    fn stammen_trenger_ikke_anforselstegn() {
        assert_eq!(stamme("Kontakter – Dokument 1 (rev. 3).docx"), "kontakter-dokument-1-rev-3");
        assert_eq!(stamme("Brosjyre æøå.PDF"), "brosjyre-aeoaa");
        assert_eq!(stamme("???.pdf"), "fil");
        assert_eq!(stamme("uten-endelse"), "uten-endelse");
        assert_eq!(stamme("../../etc/passwd"), "etc-passwd");
        assert_eq!(endelse("Spec.DOCX"), "docx");
        assert_eq!(endelse("uten"), "");
        assert_eq!(endelse(".skjult"), "");
    }

    #[test]
    fn filtypen_kjennes_paa_innholdet() {
        assert_eq!(kjenn_igjen(b"%PDF-1.7\n...", "spec.pdf"), Slag::Pdf);
        // Endelsen lyver, innholdet avgjør.
        assert_eq!(kjenn_igjen(b"\n%PDF-1.4\n", "spec.docx"), Slag::Pdf);
        assert_eq!(kjenn_igjen(b"\x89PNG\r\n\x1a\nresten", "skjerm.jpeg"), Slag::Bilde("png"));
        assert_eq!(kjenn_igjen(b"PK\x03\x04resten", "Spec.DOCX"), Slag::Dokument("docx"));
        assert_eq!(kjenn_igjen("# Plan\n\nMed æøå.\n".as_bytes(), "plan.md"), Slag::Tekst);
        assert!(matches!(kjenn_igjen(b"PK\x03\x04resten", "tall.xlsx"), Slag::Annet(g) if g.contains(".xlsx")));
        assert!(matches!(kjenn_igjen(b"<html><body>404</body></html>", "spec.pdf"), Slag::Avvist(g) if g.contains("nettside")));
        assert!(matches!(kjenn_igjen(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1", "gammel.doc"), Slag::Avvist(g) if g.contains("eldre Office")));
        assert!(matches!(kjenn_igjen(b"\x00\x01\x02\xff", "data.bin"), Slag::Annet(_)));
    }

    #[test]
    fn pdf_deles_i_sider() {
        assert_eq!(del_i_sider("en\x0cto\x0c"), vec!["en", "to"]);
        // En tom side midt i beholder plassen sin.
        assert_eq!(del_i_sider("en\x0c\x0ctre\x0c"), vec!["en", "", "tre"]);
        assert_eq!(rydd_side("\n\n   Tittel   \n\n\n\nA    B\n1    2\n\n"), "   Tittel\n\nA    B\n1    2");
        assert!(har_tekstlag("Dette er en vanlig side med nok tekst til å telle som tekst."));
        assert!(!har_tekstlag("  \n 12 \n"));
        assert_eq!(les_pdfinfo("Title: x\nPages:           3\nEncrypted:       no\n"), (Some(3), false));
        assert_eq!(les_pdfinfo("Pages: 1\nEncrypted: yes (print:yes copy:no)\n"), (Some(1), true));
        assert_eq!(les_pdfinfo("Syntax Error: kunne ikke lese\n"), (None, false));
    }

    #[test]
    fn bare_egne_mapper_er_gyldige() {
        assert!(gyldig_id("20261209-093000-spec"));
        assert!(gyldig_id("20261209-093000-spec-2"));
        assert!(!gyldig_id("20261209-093000-"));
        assert!(!gyldig_id("../20261209-093000-spec"));
        assert!(!gyldig_id("20261209-093000-Spec"));
        assert!(!gyldig_id("20261209-093000-a/b"));
        assert!(!gyldig_id("om.json"));
    }
}

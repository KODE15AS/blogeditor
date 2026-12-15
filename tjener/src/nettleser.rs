//! Nettleseren til agentene: websiden til Prosjektet, brukt slik et
//! menneske bruker den.
//!
//! En agent som har laget en webside, har til nå aldri sett den. Prøver
//! og typesjekk sier ikke om knappen virker for den som klikker. Med
//! verktøyene her åpner agenten siden, klikker, skriver og tar bilde.
//! Bildene er beviset brukeren får: de ligger i `data/bevis/<mappe>` og
//! vises under «Bevis» i panelet for Prosjektet.
//!
//! Selve nettleseren er en hodeløs Chromium som styres av
//! `hugr/nettleser/nettleser.mjs`. Tjeneren starter prosessen ved første
//! kall og stopper den når den har stått ubrukt.
//!
//! Nettleseren går til porten der websiden ligger på roten
//! (`proxy::web_rot`), altså den samme siden som ruten til høyre og
//! «Egen fane» viser. Den når derfor bare det Ravnkodr selv har startet:
//! det som er i drift, klikker ingen agent i.

use std::{
    path::PathBuf,
    process::Stdio,
    time::{Duration, Instant},
};

use serde::Serialize;
use serde_json::{json, Value};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    process::{Child, ChildStdin, ChildStdout},
};

use crate::App;

/// Så lenge får nettleseren stå ubrukt før den stoppes.
const UBRUKT_SEK: u64 = 600;
/// Så mange bilder beholdes for hvert Prosjekt. De eldste fjernes.
const MAKS_BILDER: usize = 60;

pub struct Okt {
    barn: Child,
    inn: ChildStdin,
    ut: Lines<BufReader<ChildStdout>>,
    sist: Instant,
}

/// Det et verktøy svarer agenten.
pub struct Svar {
    pub tekst: String,
    pub feilet: bool,
    /// Et bilde av siden, som PNG.
    pub bilde: Option<Vec<u8>>,
}

impl Svar {
    fn feil(tekst: impl Into<String>) -> Self {
        Svar { tekst: tekst.into(), feilet: true, bilde: None }
    }
}

fn start(app: &App) -> Result<Okt, String> {
    let skript = app.o.hugr.join("nettleser/nettleser.mjs");
    let mut barn = tokio::process::Command::new(&app.o.node)
        .arg(&skript)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("Nettleseren lot seg ikke starte ({} {}): {e}", app.o.node, skript.display()))?;
    let inn = barn.stdin.take().ok_or("Nettleseren har ingen inngang.")?;
    let ut = barn.stdout.take().ok_or("Nettleseren har ingen utgang.")?;
    Ok(Okt { barn, inn, ut: BufReader::new(ut).lines(), sist: Instant::now() })
}

/// Sender ett kall til nettleseren og venter på svaret.
async fn kall(app: &App, k: Value, sekunder: u64) -> Result<Value, String> {
    let mut laas = app.nettleser.lock().await;
    if laas.is_none() {
        *laas = Some(start(app)?);
    }
    let Some(okt) = laas.as_mut() else { return Err("Nettleseren startet ikke.".into()) };
    okt.sist = Instant::now();
    let linje = k.to_string() + "\n";
    let svar = tokio::time::timeout(Duration::from_secs(sekunder), async {
        okt.inn.write_all(linje.as_bytes()).await?;
        okt.inn.flush().await?;
        okt.ut.next_line().await
    })
    .await;
    match svar {
        Ok(Ok(Some(linje))) => serde_json::from_str(&linje).map_err(|e| format!("Nettleseren svarte med noe annet enn JSON: {e}")),
        annet => {
            // Prosessen er borte eller henger. Neste kall starter en ny.
            if let Some(mut okt) = laas.take() {
                let _ = okt.barn.kill().await;
            }
            Err(match annet {
                Err(_) => format!("Nettleseren svarte ikke på {sekunder} sekunder, og er startet på nytt. Åpne siden igjen med «aapne»."),
                _ => "Nettleseren stoppet uventet, og startes på nytt ved neste kall. Åpne siden igjen med «aapne».".to_string(),
            })
        }
    }
}

/// Stopper nettleseren. Gjøres når Prosjektet forlates.
pub async fn lukk(app: &App) {
    if let Some(mut okt) = app.nettleser.lock().await.take() {
        let _ = okt.barn.kill().await;
    }
}

/// Stopper nettleseren når den har stått ubrukt. Den bruker minne.
pub async fn rydd(app: &App) {
    let mut laas = app.nettleser.lock().await;
    if laas.as_ref().is_some_and(|o| o.sist.elapsed() > Duration::from_secs(UBRUKT_SEK)) {
        if let Some(mut okt) = laas.take() {
            let _ = okt.barn.kill().await;
        }
    }
}

/// Mappen med bildene til et Prosjekt.
pub fn bevismappe(app: &App, mappenavn: &str) -> PathBuf {
    app.o.data.join("bevis").join(mappenavn)
}

#[derive(Serialize)]
pub struct Bevis {
    pub fil: String,
    /// Det agenten kalte bildet.
    pub navn: String,
    /// «ÅÅÅÅ-MM-DD TT:MM:SS»
    pub tid: String,
}

/// Bildene til et Prosjekt, de nyeste først.
pub fn bevis(app: &App, mappenavn: &str) -> Vec<Bevis> {
    let Ok(poster) = std::fs::read_dir(bevismappe(app, mappenavn)) else { return Vec::new() };
    let mut filer: Vec<String> = poster.flatten().map(|p| p.file_name().to_string_lossy().to_string()).filter(|n| gyldig_bevis(n)).collect();
    filer.sort();
    filer.reverse();
    filer
        .into_iter()
        .map(|fil| {
            // «20261208-183000-navn.png»
            let (d, t) = (&fil[0..8], &fil[9..15]);
            Bevis {
                navn: fil[16..fil.len() - 4].replace('-', " "),
                tid: format!("{}-{}-{} {}:{}:{}", &d[0..4], &d[4..6], &d[6..8], &t[0..2], &t[2..4], &t[4..6]),
                fil,
            }
        })
        .collect()
}

/// Er navnet en fil dette verktøyet har skrevet? Stopper også stier ut
/// av mappen.
pub fn gyldig_bevis(fil: &str) -> bool {
    let b = fil.as_bytes();
    fil.len() > 20
        && fil.is_ascii()
        && fil.ends_with(".png")
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'-'
        && b[9..15].iter().all(u8::is_ascii_digit)
        && b[15] == b'-'
        && fil[16..fil.len() - 4].chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Navnet agenten ga bildet, som en del av et filnavn.
fn filnavn(navn: &str) -> String {
    let mut ut = String::new();
    for c in navn.trim().to_lowercase().chars() {
        let c = match c {
            'æ' => 'a',
            'ø' => 'o',
            'å' => 'a',
            c if c.is_ascii_lowercase() || c.is_ascii_digit() => c,
            _ => '-',
        };
        if c != '-' || !ut.ends_with('-') {
            ut.push(c);
        }
    }
    let ut: String = ut.trim_matches('-').chars().take(48).collect();
    let ut = ut.trim_matches('-').to_string();
    if ut.is_empty() {
        "side".into()
    } else {
        ut
    }
}

/// Det agenten leser om siden etter et kall.
fn om_siden(side: &Value) -> String {
    let felt = |n: &str| side.get(n).and_then(Value::as_str).unwrap_or_default();
    let mut ut = format!("Side: {}", felt("sti"));
    if !felt("tittel").is_empty() {
        ut.push_str(&format!(" («{}»)", felt("tittel")));
    }
    if let Some(status) = side.get("status").and_then(Value::as_u64) {
        ut.push_str(&format!(", svar {status}"));
    }
    let hendelser: Vec<&str> = side.get("hendelser").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    if !hendelser.is_empty() {
        ut.push_str("\n\nSiden meldte:\n");
        ut.push_str(&hendelser.iter().map(|h| format!("- {h}")).collect::<Vec<_>>().join("\n"));
    }
    ut.push_str("\n\nInnholdet, slik en skjermleser ser det:\n");
    ut.push_str(felt("innhold"));
    ut
}

/// Utfører et verktøy fra MCP-tjeneren `ravnkodr-nettleser`.
pub async fn verktoy(app: &App, navn: &str, arg: &Value) -> Svar {
    let (mappenavn, har_web, i_drift) = {
        let t = app.t.lock().await;
        (t.aapent.clone(), t.web.is_some(), t.kjorte_ved_aapning)
    };
    let Some(mappenavn) = mappenavn else { return Svar::feil("Ingen Prosjekt er åpent.") };
    if !har_web {
        return Svar::feil(if i_drift {
            "Prosjektet er i drift, og websiden til det som er i drift, vises ikke i Ravnkodr. Nettleseren når bare websiden til en container som er bygget og startet herfra."
        } else {
            "Prosjektet har ingen webside som kjører i Ravnkodr akkurat nå. Containeren må være bygget og startet (verktøyet «bygg» hos Verifiserer), og svare på porten sin. Prøv igjen når den er oppe."
        });
    }
    let tekst = |n: &str| arg.get(n).and_then(Value::as_str).unwrap_or_default().to_string();
    let mut k = match navn {
        "aapne" => json!({
            "hva": "aapne",
            "prosjekt": mappenavn,
            "rot": format!("http://127.0.0.1:{}", app.o.webport),
            "bruker": app.o.brukere.first().cloned().unwrap_or_default(),
            "sti": if tekst("sti").is_empty() { "/".to_string() } else { tekst("sti") },
        }),
        "klikk" => json!({ "hva": "klikk", "paa": tekst("paa"), "rolle": arg.get("rolle").cloned().unwrap_or(Value::Null) }),
        "skriv" => json!({ "hva": "skriv", "felt": tekst("felt"), "tekst": tekst("tekst"), "send": arg.get("send").and_then(Value::as_bool).unwrap_or(false) }),
        "velg" => json!({ "hva": "velg", "felt": tekst("felt"), "verdi": tekst("verdi") }),
        "se" => json!({ "hva": "se" }),
        "bilde" => json!({ "hva": "bilde", "hele": arg.get("hele").and_then(Value::as_bool).unwrap_or(false) }),
        annet => return Svar::feil(format!("Ukjent verktøy: {annet}")),
    };
    if let Some(nr) = arg.get("nr").and_then(Value::as_u64) {
        k["nr"] = json!(nr);
    }
    let mut fil = None;
    if navn == "bilde" {
        let mappe = bevismappe(app, &mappenavn);
        if let Err(e) = std::fs::create_dir_all(&mappe) {
            return Svar::feil(format!("Mappen for bildene lot seg ikke lage: {e}"));
        }
        let sti = mappe.join(format!("{}-{}.png", chrono::Local::now().format("%Y%m%d-%H%M%S"), filnavn(&tekst("navn"))));
        k["fil"] = json!(sti);
        fil = Some(sti);
    }
    let svar = match kall(app, k, 90).await {
        Ok(s) => s,
        Err(e) => return Svar::feil(e),
    };
    let side = svar.get("side").filter(|s| !s.is_null()).map(om_siden).unwrap_or_default();
    if svar.get("ok").and_then(Value::as_bool) != Some(true) {
        let feil = svar.get("feil").and_then(Value::as_str).unwrap_or("Nettleseren ga ingen grunn.");
        return Svar::feil(format!("{feil}\n\n{side}").trim().to_string());
    }
    let Some(fil) = fil else { return Svar { tekst: side, feilet: false, bilde: None } };
    let bilde = match std::fs::read(&fil) {
        Ok(b) => b,
        Err(e) => return Svar::feil(format!("Bildet ble ikke skrevet: {e}")),
    };
    // Bare de nyeste bildene beholdes.
    for gammel in bevis(app, &mappenavn).iter().skip(MAKS_BILDER) {
        let _ = std::fs::remove_file(bevismappe(app, &mappenavn).join(&gammel.fil));
    }
    let navn = fil.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    Svar {
        tekst: format!("Bildet er lagret som bevis: {navn}. Brukeren ser det under «Bevis» i panelet for Prosjektet. Vis til det med filnavnet.\n\n{side}"),
        feilet: false,
        bilde: Some(bilde),
    }
}

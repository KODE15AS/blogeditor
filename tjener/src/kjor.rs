//! Kjører et program i containeren og venter på det, med en frist.
//! Brukes til poppler og pandoc, som lager tekstutgaven av filene
//! brukeren laster opp (`innboks.rs`).

use std::{path::Path, time::Duration};

/// Kjører et program og gir det som ble skrevet. Feiler programmet, er
/// feilen det som ble skrevet.
pub async fn kjor(program: &str, argumenter: &[&str], mappe: &Path, sekunder: u64) -> Result<String, String> {
    let barn = tokio::process::Command::new(program)
        .args(argumenter)
        .current_dir(mappe)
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

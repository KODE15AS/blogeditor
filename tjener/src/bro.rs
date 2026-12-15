//! Broen fra agentene til editoren.
//!
//! Innlegget lever i nettleseren mens det redigeres. Et verktøy som
//! leser eller endrer innlegget, utføres derfor av vinduet der editoren
//! er åpen: verktøykallet legges i en kø her, vinduet henter det
//! (`GET /api/bro/neste`, som venter til det kommer noe), gjør endringen
//! i editoren og svarer (`POST /api/bro/svar`). Da er endringen fra en
//! agent ett steg i den samme angrehistorikken som brukerens egne.
//!
//! Zoo Code arbeider uansett bare mens et vindu er åpent, så innlegget
//! trenger ingen kopi på tjeneren. Følgen er én bruker om gangen.
//!
//! Er editoren åpen i flere vinduer, går kallene til det vinduet
//! brukeren sist brukte: hvert vindu sier hvor lenge det er siden noen
//! rørte det, og bare det sist brukte får hente fra køen.

use std::{
    collections::{HashMap, VecDeque},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::{oneshot, Mutex, Notify};

use crate::App;

/// Så lenge venter et vindu på et kall før det spør på nytt.
const VENT: Duration = Duration::from_secs(25);
/// Har ikke noe vindu spurt på så lenge, er editoren ikke åpen.
const BORTE: Duration = Duration::from_secs(40);
/// Det lengste et verktøy får bruke i vinduet.
const FRIST: Duration = Duration::from_secs(120);

#[derive(Default)]
pub struct Bro {
    ko: Mutex<VecDeque<Value>>,
    kommet: Notify,
    venter: Mutex<HashMap<u64, oneshot::Sender<Svar>>>,
    sist_spurt: Mutex<Option<Instant>>,
    vinduer: Mutex<HashMap<String, Vindu>>,
    neste: AtomicU64,
}

/// Et vindu som har editoren åpen.
struct Vindu {
    /// Sist vinduet spurte etter et kall.
    spurt: Instant,
    /// Sist noen brukte vinduet.
    brukt: Instant,
}

#[derive(Deserialize)]
pub struct Sporring {
    /// Navnet vinduet har gitt seg selv.
    #[serde(default)]
    vindu: String,
    /// Millisekunder siden noen brukte vinduet.
    #[serde(default)]
    stille: u64,
}

#[derive(Deserialize)]
pub struct Svar {
    id: u64,
    ok: bool,
    /// Det agenten får lese: resultatet, eller grunnen til at det ikke gikk.
    tekst: String,
}

impl Bro {
    /// Ber vinduet utføre et verktøy. `Err` er en melding til agenten.
    pub async fn spor(&self, verktoy: &str, argumenter: &Value) -> Result<String, String> {
        let aapen = self.sist_spurt.lock().await.is_some_and(|t| t.elapsed() < BORTE);
        if !aapen {
            return Err("Editoren er ikke åpen i noe vindu, så innlegget kan ikke leses eller endres nå. Be brukeren åpne Blogeditor.".into());
        }
        let id = self.neste.fetch_add(1, Ordering::Relaxed) + 1;
        let (send, motta) = oneshot::channel();
        self.venter.lock().await.insert(id, send);
        self.ko.lock().await.push_back(json!({ "id": id, "verktoy": verktoy, "argumenter": argumenter }));
        self.kommet.notify_waiters();
        let svar = tokio::time::timeout(FRIST, motta).await;
        self.venter.lock().await.remove(&id);
        match svar {
            Ok(Ok(s)) if s.ok => Ok(s.tekst),
            Ok(Ok(s)) => Err(s.tekst),
            _ => {
                // Ingen hentet kallet: ta det ut av køen, så det ikke utføres senere.
                self.ko.lock().await.retain(|k| k.get("id").and_then(Value::as_u64) != Some(id));
                Err("Editoren svarte ikke. Vinduet kan være lukket eller i bakgrunnen.".into())
            }
        }
    }
}

/// Vinduet henter neste kall. Venter til det kommer et, eller svarer 204.
pub async fn neste(State(app): State<Arc<App>>, Query(s): Query<Sporring>) -> Response {
    let bro = &app.bro;
    let naa = Instant::now();
    let slutt = naa + VENT;
    let brukt = naa.checked_sub(Duration::from_millis(s.stille)).unwrap_or(naa);
    loop {
        let naa = Instant::now();
        *bro.sist_spurt.lock().await = Some(naa);
        let valgt = {
            let mut vinduer = bro.vinduer.lock().await;
            vinduer.insert(s.vindu.clone(), Vindu { spurt: naa, brukt });
            vinduer.retain(|_, v| v.spurt.elapsed() < BORTE);
            // Det sist brukte vinduet. Er to like, avgjør navnet, så bare ett henter.
            vinduer.iter().max_by(|a, b| a.1.brukt.cmp(&b.1.brukt).then_with(|| a.0.cmp(b.0))).map(|(navn, _)| navn == &s.vindu).unwrap_or(true)
        };
        if valgt {
            if let Some(kall) = bro.ko.lock().await.pop_front() {
                return Json(kall).into_response();
            }
        }
        let igjen = slutt.saturating_duration_since(Instant::now());
        // Et vindu som ikke er valgt, ser etter på nytt hvert sekund: det valgte kan ha blitt lukket.
        let vent = if valgt { igjen } else { igjen.min(Duration::from_secs(1)) };
        if igjen.is_zero() {
            return StatusCode::NO_CONTENT.into_response();
        }
        let _ = tokio::time::timeout(vent, bro.kommet.notified()).await;
        if Instant::now() >= slutt {
            return StatusCode::NO_CONTENT.into_response();
        }
    }
}

/// Vinduet svarer på et kall.
pub async fn svar(State(app): State<Arc<App>>, Json(s): Json<Svar>) -> Response {
    match app.bro.venter.lock().await.remove(&s.id) {
        Some(send) => {
            let _ = send.send(s);
            StatusCode::NO_CONTENT.into_response()
        }
        // Agenten ga opp å vente.
        None => StatusCode::GONE.into_response(),
    }
}

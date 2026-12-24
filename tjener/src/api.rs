//! API-et flaten bruker for samtalen: agenten, innstillingene,
//! historikken og filene brukeren laster opp.

use std::{sync::Arc, time::Duration};

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{hugr, innboks, innstillinger, samtaler, App};

/// En feil flaten viser til brukeren.
pub struct Feil(pub StatusCode, pub String);

impl IntoResponse for Feil {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "feil": self.1 }))).into_response()
    }
}

impl From<anyhow::Error> for Feil {
    fn from(e: anyhow::Error) -> Self {
        Feil(StatusCode::BAD_REQUEST, e.to_string())
    }
}

pub type Svar<T> = Result<Json<T>, Feil>;

/// Kjører arbeidet ferdig også når nettleseren slipper forbindelsen.
pub async fn ferdig<T: Send + 'static>(arbeid: impl std::future::Future<Output = anyhow::Result<T>> + Send + 'static) -> Result<T, Feil> {
    match tokio::spawn(arbeid).await {
        Ok(svar) => Ok(svar?),
        Err(e) => Err(Feil(StatusCode::INTERNAL_SERVER_ERROR, format!("Arbeidet stoppet uventet: {e}"))),
    }
}

fn kod_sti(sti: &str) -> String {
    sti.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

/// Går det en samtale akkurat nå?
pub fn opptatt(app: &App) -> bool {
    let Ok(poster) = std::fs::read_dir(hugr::lager(app).join("tasks")) else { return false };
    let mapper: Vec<std::path::PathBuf> = poster.flatten().map(|p| p.path()).collect();
    samtaler::gaar(mapper.iter().map(|m| m.as_path()))
}

#[derive(Serialize)]
pub struct TilstandUt {
    /// Adressen til samtalen med Zoo Code.
    ide: String,
    agent: String,
    /// «dirigent» eller «velg»: om agenten kan velges i linjen over samtalen.
    samtale: String,
    agenter: Vec<hugr::AgentIListe>,
    opptatt: bool,
    /// Samtalen som står i ruten. `None` når ruten viser en tom samtale.
    denne: Option<samtaler::SamtaleUt>,
    /// Bitvordr har levert nøkkelen til Opper. Uten den svarer ikke agentene.
    opper: bool,
    /// Navnet på den som er logget inn: fra Kontakter, eller brukeren Tailscale oppgir.
    bruker: String,
    /// «kontakter» eller «tailscale». Bare med Kontakter kan man logge ut.
    innlogget: Option<crate::innlogging::Kilde>,
    /// Rettigheten fra Kontakter, sist spurt. Tjeneren spør på nytt før
    /// noe faktisk publiseres.
    kan_publisere: bool,
    /// En annen skriver i Blogeditor nå. Flaten tilbyr «Ta over».
    skriver: Option<String>,
    /// Sekunder til økten fra Kontakter går ut. Flaten fornyer den før.
    okt_igjen: Option<u64>,
    /// Navnet på nettstedet innleggene lagres på. Tom når Blogeditor ikke er koblet til WordPress.
    wordpress: String,
    sandkasse: bool,
    /// Brevene som venter på Autoblog, de eldste først.
    epost: Vec<crate::epost::Brev>,
}

pub async fn tilstand(
    State(app): State<Arc<App>>,
    h: axum::http::HeaderMap,
    person: Option<axum::Extension<crate::innlogging::Person>>,
    annen: Option<axum::Extension<crate::innlogging::Opptatt>>,
) -> Svar<TilstandUt> {
    let okt_igjen = crate::innlogging::igjen(&app, &h).await;
    let f = innstillinger::les_fasit(&app)?;
    let i = innstillinger::les(&app, &f);
    let epost = app.epost.venter().await;
    let t = app.t.lock().await;
    Ok(Json(TilstandUt {
        ide: format!("/ide/?folder={}", kod_sti(&hugr::arbeidsmappe(&app).to_string_lossy())),
        opptatt: opptatt(&app),
        denne: samtaler::denne(&app, &f),
        agent: hugr::gjeldende_agent(&f, &i, &t.agent),
        samtale: i.samtale.clone(),
        agenter: hugr::agentliste(&f, &i),
        opper: app.o.opper_nokkel().is_some(),
        bruker: person.as_ref().map(|p| p.navn.clone()).unwrap_or_default(),
        innlogget: person.as_ref().map(|p| p.kilde),
        kan_publisere: person.as_ref().is_some_and(|p| p.kan_publisere),
        skriver: annen.and_then(|a| a.0 .0.clone()),
        okt_igjen,
        wordpress: if app.o.wp_base.is_empty() { String::new() } else { app.o.wp_navn.clone() },
        sandkasse: app.o.sandkasse,
        epost,
    }))
}

pub async fn les_innstillinger(State(app): State<Arc<App>>) -> Svar<Value> {
    let f = innstillinger::les_fasit(&app)?;
    let i = innstillinger::les(&app, &f);
    Ok(Json(json!({ "innstillinger": i, "trinn": f.trinn, "agenter": hugr::agentliste(&f, &i) })))
}

pub async fn sett_innstillinger(State(app): State<Arc<App>>, Json(i): Json<innstillinger::Innstillinger>) -> Svar<Value> {
    let f = innstillinger::les_fasit(&app)?;
    let modeller = innstillinger::modeller(&app).await;
    innstillinger::lagre(&app, &f, &i, &modeller)?;
    // Zoo Code leser modellprofilene og modusene når vinduet lastes.
    // Flaten laster samtalen på nytt etter dette.
    hugr::skriv_alt(&app).await?;
    app.lagre_tilstand().await;
    les_innstillinger(State(app)).await
}

pub async fn modeller(State(app): State<Arc<App>>) -> Json<Vec<innstillinger::Modell>> {
    Json(innstillinger::modeller(&app).await)
}

#[derive(Deserialize)]
pub struct AgentInn {
    modus: String,
}

pub async fn sett_agent(State(app): State<Arc<App>>, Json(a): Json<AgentInn>) -> Svar<Value> {
    let agent = hugr::sett_agent(&app, &a.modus).await?;
    Ok(Json(json!({ "agent": agent })))
}

#[derive(Deserialize)]
pub struct KontekstInn {
    slag: Option<String>,
    #[serde(default)]
    id: String,
    #[serde(default)]
    om: String,
}

/// Blokken markøren står i, meldt av editoren (`hugr::skriv_kontekst`).
pub async fn kontekst(State(app): State<Arc<App>>, Json(k): Json<KontekstInn>) -> Svar<Value> {
    hugr::skriv_kontekst(&app, k.slag.as_deref(), &k.id, &k.om)?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn stopp(State(app): State<Arc<App>>) -> Json<Value> {
    let svar = hugr::kommando(&app, json!({ "kommando": "stopp" }), Duration::from_secs(5)).await;
    Json(json!({ "stoppet": svar.is_some() }))
}

/// Det som gjelder i Zoo Code nå: agenten, modellen og takene. Viser om
/// innstillingene er kommet fram til Zoo Code.
pub async fn zoo(State(app): State<Arc<App>>) -> Svar<Value> {
    match hugr::kommando(&app, json!({ "kommando": "tilstand" }), Duration::from_secs(8)).await {
        Some(svar) => Ok(Json(svar)),
        None => Err(Feil(StatusCode::CONFLICT, "Ingen vindu er åpent mot Blogeditor.".into())),
    }
}

#[derive(Deserialize)]
pub struct OppdragInn {
    tekst: String,
    /// Agenten oppdraget går til. Uten: den som er valgt.
    #[serde(default)]
    modus: Option<String>,
}

/// Starter en ny samtale hos agenten som er valgt, eller hos `modus`.
/// Krever at et vindu er åpent: Zoo Code arbeider bare da.
pub async fn oppdrag(State(app): State<Arc<App>>, Json(o): Json<OppdragInn>) -> Svar<Value> {
    if o.tekst.trim().is_empty() {
        return Err(Feil(StatusCode::BAD_REQUEST, "Oppdraget er tomt.".into()));
    }
    let f = innstillinger::les_fasit(&app)?;
    let i = innstillinger::les(&app, &f);
    let agent = match o.modus {
        Some(m) if f.agent(&m).is_some() => m,
        Some(m) => return Err(Feil(StatusCode::BAD_REQUEST, format!("Agenten «{m}» finnes ikke."))),
        None => hugr::gjeldende_agent(&f, &i, &app.t.lock().await.agent),
    };
    let profil = f.agent(&agent).map(|a| a.trinn.clone()).unwrap_or_default();
    match hugr::kommando(&app, json!({ "kommando": "oppdrag", "tekst": o.tekst, "modus": agent, "profil": profil }), Duration::from_secs(8)).await {
        Some(svar) => Ok(Json(svar)),
        None => Err(Feil(StatusCode::CONFLICT, "Ingen vindu er åpent mot Blogeditor. Agentene arbeider bare mens et vindu er åpent.".into())),
    }
}

pub async fn samtaler(State(app): State<Arc<App>>) -> Svar<Vec<samtaler::SamtaleUt>> {
    Ok(Json(samtaler::liste(&app)?))
}

pub async fn aapne_samtale(State(app): State<Arc<App>>, Path(id): Path<String>) -> Svar<Value> {
    samtaler::aapne(&app, &id).await?;
    Ok(Json(json!({ "aapnet": id })))
}

#[derive(Deserialize)]
pub struct Bekreft {
    /// Brukeren har svart ja på «Er du sikker?».
    pub bekreftet: bool,
}

pub async fn slett_samtale(State(app): State<Arc<App>>, Path(id): Path<String>, Json(b): Json<Bekreft>) -> Svar<Value> {
    if !b.bekreftet {
        return Err(Feil(StatusCode::BAD_REQUEST, "Slettingen er ikke bekreftet. Ingenting er slettet.".into()));
    }
    let (a, i) = (app.clone(), id.clone());
    ferdig(async move { samtaler::slett(&a, &i).await }).await?;
    Ok(Json(json!({ "slettet": id })))
}

#[derive(Deserialize)]
pub struct OpplastInn {
    /// Navnet fila har hos brukeren.
    navn: String,
}

#[derive(Serialize)]
pub struct OpplastSvar {
    fil: innboks::Fil,
    /// Henvisningen står i skrivefeltet.
    satt_inn: bool,
    /// Grunnen når den ikke gjør det. Fila ligger i innboksen uansett.
    grunn: String,
}

/// Tar imot en fil til samtalen: kroppen er fila, navnet står i
/// adressen. Fila legges i innboksen, og henvisningen settes inn i
/// skrivefeltet. Den sendes ikke.
pub async fn opplast(
    State(app): State<Arc<App>>,
    Query(q): Query<OpplastInn>,
    kropp: Result<axum::body::Bytes, axum::extract::rejection::BytesRejection>,
) -> Svar<OpplastSvar> {
    // axum stopper det som er over grensen, før hele fila er lest.
    let kropp = kropp.map_err(|e| {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            Feil(StatusCode::PAYLOAD_TOO_LARGE, format!("«{}» er for stor. Blogeditor tar imot filer opp til {} MB.", q.navn, innboks::MAKS_BYTES / 1_048_576))
        } else {
            Feil(StatusCode::BAD_REQUEST, format!("Fila kom ikke fram: {e}"))
        }
    })?;
    // Tekstutgaven lages ferdig også når nettleseren slipper forbindelsen.
    let fil = ferdig({
        let app = app.clone();
        async move { innboks::ta_imot(&app, &q.navn, &kropp).await }
    })
    .await?;
    let (satt_inn, grunn) = match innboks::sett_inn(&app, &fil.id).await {
        Ok(()) => (true, String::new()),
        Err(e) => (false, e.to_string()),
    };
    Ok(Json(OpplastSvar { fil, satt_inn, grunn }))
}

pub async fn innboks(State(app): State<Arc<App>>) -> Svar<Vec<innboks::Fil>> {
    Ok(Json(innboks::liste(&app)))
}

pub async fn sett_inn_opplastet(State(app): State<Arc<App>>, Path(id): Path<String>) -> Svar<Value> {
    innboks::sett_inn(&app, &id).await?;
    Ok(Json(json!({ "satt_inn": id })))
}

pub async fn slett_opplastet(State(app): State<Arc<App>>, Path(id): Path<String>) -> Svar<Value> {
    innboks::slett(&app, &id).await?;
    Ok(Json(json!({ "slettet": id })))
}

/// Originalen eller tekstutgaven av en opplastet fil, til nettleseren.
pub async fn opplastet_fil(State(app): State<Arc<App>>, Path((id, fil)): Path<(String, String)>) -> Result<Response, Feil> {
    use axum::http::header;
    let (bytes, innholdstype, vises) = innboks::hent(&app, &id, &fil).await.map_err(|e| Feil(StatusCode::NOT_FOUND, e.to_string()))?;
    let hvordan = if vises { "inline" } else { "attachment" };
    let mut svar = (
        [
            (header::CONTENT_TYPE, innholdstype.to_string()),
            // Navnet i mappen har bare små bokstaver, tall, bindestrek og punktum.
            (header::CONTENT_DISPOSITION, format!("{hvordan}; filename=\"{fil}\"")),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
            (header::CACHE_CONTROL, "private, max-age=3600".to_string()),
        ],
        bytes,
    )
        .into_response();
    // Det som vises, får ikke kjøre noe. PDF er unntatt: nettleseren
    // viser ikke en PDF i en sandkasse, og PDF-leseren er sin egen.
    if innholdstype != "application/pdf" {
        svar.headers_mut().insert(header::CONTENT_SECURITY_POLICY, axum::http::HeaderValue::from_static("sandbox"));
    }
    Ok(svar)
}

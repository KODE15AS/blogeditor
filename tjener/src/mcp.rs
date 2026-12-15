//! MCP-tjeneren `blogeditor`: alt agentene kan gjøre.
//!
//! Agentene har verken terminal eller filer. Modusene deres i Zoo Code
//! har bare gruppen `mcp`, og den eneste MCP-tjeneren er denne. Det som
//! ikke er et verktøy her, kan en agent ikke gjøre.
//!
//! Protokollen er MCP over HTTP (Streamable HTTP) uten strøm: hvert
//! kall er en POST med ett JSON-RPC-kall, og svaret er JSON.

use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};

use crate::{innboks, App};

/// Navnet på tjeneren, slik Zoo Code kjenner den.
pub const NAVN: &str = "blogeditor";

pub async fn ikke_stotte() -> Response {
    (StatusCode::METHOD_NOT_ALLOWED, "Tjeneren svarer bare på POST.\n").into_response()
}

/// Det tjeneren gir en agent, slik det står i Innstillinger.
pub fn om(tjener: &str) -> String {
    match tjener {
        NAVN => "leser og endrer innlegget gjennom verktøyene i Blogeditor".to_string(),
        annet => format!("verktøyene fra {annet}"),
    }
}

/// Et svar til agenten: teksten, bilder den skal se, og om det feilet.
pub struct Verktoysvar {
    pub tekst: String,
    pub bilder: Vec<(Vec<u8>, &'static str)>,
    pub feilet: bool,
}

impl Verktoysvar {
    pub fn ok(tekst: impl Into<String>) -> Self {
        Self { tekst: tekst.into(), bilder: Vec::new(), feilet: false }
    }
    pub fn feil(tekst: impl Into<String>) -> Self {
        Self { tekst: tekst.into(), bilder: Vec::new(), feilet: true }
    }
}

fn verktoy() -> Value {
    json!([{
        "name": "les_vedlegg",
        "description": "Leser en fil brukeren har lastet opp til samtalen. En linje «Vedlagt fil: <id>» i oppdraget er en slik fil. Svarer med teksten i fila: Word-dokumenter og PDF-er som Markdown, tekstfiler som de er. Et bilde får du som bilde.",
        "inputSchema": {
            "type": "object",
            "properties": { "id": { "type": "string", "description": "Id-en som står etter «Vedlagt fil:», for eksempel 20261215-093000-utkast." } },
            "required": ["id"],
            "additionalProperties": false,
        },
    }])
}

/// Navnene på verktøyene. Alle godkjennes uten spørsmål (`hugr::skriv_alt`).
pub fn verktoynavn() -> Vec<String> {
    verktoy().as_array().map(|a| a.iter().filter_map(|v| v.get("name").and_then(Value::as_str).map(str::to_string)).collect()).unwrap_or_default()
}

pub async fn kall(State(app): State<Arc<App>>, Json(k): Json<Value>) -> Response {
    let metode = k.get("method").and_then(Value::as_str).unwrap_or_default();
    // Et varsel har ingen id og skal ikke ha svar.
    let Some(id) = k.get("id").cloned() else { return StatusCode::ACCEPTED.into_response() };
    let resultat = match metode {
        "initialize" => Ok(json!({
            "protocolVersion": k.pointer("/params/protocolVersion").and_then(Value::as_str).unwrap_or("2025-03-26"),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": NAVN, "version": env!("CARGO_PKG_VERSION") },
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": verktoy() })),
        "tools/call" => {
            let navn = k.pointer("/params/name").and_then(Value::as_str).unwrap_or_default().to_string();
            let arg = k.pointer("/params/arguments").cloned().unwrap_or(Value::Null);
            match utfor(&app, &navn, &arg).await {
                Some(s) => {
                    use base64::Engine;
                    let mut innhold = vec![json!({ "type": "text", "text": s.tekst })];
                    for (bytes, slag) in s.bilder {
                        innhold.push(json!({ "type": "image", "data": base64::engine::general_purpose::STANDARD.encode(bytes), "mimeType": slag }));
                    }
                    Ok(json!({ "content": innhold, "isError": s.feilet }))
                }
                None => Err((-32602, format!("Ukjent verktøy: {navn}"))),
            }
        }
        _ => Err((-32601, format!("Ukjent metode: {metode}"))),
    };
    Json(match resultat {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
        Err((kode, melding)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": kode, "message": melding } }),
    })
    .into_response()
}

/// Utfører ett verktøy. `None` når verktøyet ikke finnes.
async fn utfor(app: &Arc<App>, navn: &str, arg: &Value) -> Option<Verktoysvar> {
    let tekst = |felt: &str| arg.get(felt).and_then(Value::as_str).unwrap_or_default().to_string();
    Some(match navn {
        "les_vedlegg" => les_vedlegg(app, &tekst("id")).await,
        _ => return None,
    })
}

/// Det lengste et verktøy svarer med av tekst fra en opplastet fil.
const MAKS_TEGN: usize = 120_000;

async fn les_vedlegg(app: &App, id: &str) -> Verktoysvar {
    let id = id.trim();
    let om = match innboks::finn(app, id) {
        Ok(om) => om,
        Err(_) => return Verktoysvar::feil(format!("Fant ingen opplastet fil med id «{id}». Id-en står etter «Vedlagt fil:» i oppdraget.")),
    };
    let mappe = innboks::mappe(app).join(&om.id);
    if om.slag == "bilde" {
        return match tokio::fs::read(mappe.join(&om.fil)).await {
            Ok(bytes) => {
                let slag = match om.fil.rsplit('.').next() {
                    Some("png") => "image/png",
                    Some("gif") => "image/gif",
                    Some("webp") => "image/webp",
                    _ => "image/jpeg",
                };
                Verktoysvar { tekst: format!("Bildet «{}».", om.navn), bilder: vec![(bytes, slag)], feilet: false }
            }
            Err(e) => Verktoysvar::feil(format!("Bildet lot seg ikke lese: {e}")),
        };
    }
    let fil = match (&om.tekst, om.slag.as_str()) {
        (Some(t), _) => t.clone(),
        (None, "tekst") => om.fil.clone(),
        _ => return Verktoysvar::feil(format!("«{}» har ingen tekstutgave. {}", om.navn, om.merknad)),
    };
    match tokio::fs::read_to_string(mappe.join(&fil)).await {
        Ok(t) if t.chars().count() > MAKS_TEGN => Verktoysvar::ok(format!("{}\n\n… [resten av «{}» er utelatt: fila er lengre enn {MAKS_TEGN} tegn]", t.chars().take(MAKS_TEGN).collect::<String>(), om.navn)),
        Ok(t) => Verktoysvar::ok(t),
        Err(e) => Verktoysvar::feil(format!("«{}» lot seg ikke lese: {e}", om.navn)),
    }
}

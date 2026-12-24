//! MCP-tjenerne `blogeditor` og `blogeditor-les`: alt agentene kan gjøre.
//!
//! Agentene har verken terminal eller filer. Modusene deres i Zoo Code
//! har bare gruppen `mcp`, og de eneste MCP-tjenerne er disse to. Det som
//! ikke er et verktøy her, kan en agent ikke gjøre. Det finnes ikke noe
//! verktøy for å publisere.
//!
//! `blogeditor-les` (`/mcp/les`) har bare verktøyene som leser, for en
//! agent med `bare_lese` i fasiten: den som bare skal lese, kan heller
//! ikke endre. Ingen av de fire agentene har det nå.
//!
//! Verktøyene som leser eller endrer innlegget, utføres i vinduet der
//! editoren er åpen (`bro.rs`, og `flate/src/innlegg/verktoy.ts`).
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
/// Tjeneren som bare leser.
pub const NAVN_LES: &str = "blogeditor-les";

pub async fn ikke_stotte() -> Response {
    (StatusCode::METHOD_NOT_ALLOWED, "Tjeneren svarer bare på POST.\n").into_response()
}

/// Det tjeneren gir en agent, slik det står i Innstillinger.
pub fn om(tjener: &str) -> String {
    match tjener {
        NAVN => "leser og endrer innlegget gjennom verktøyene i Blogeditor, og lagrer utkast. Publiserer ikke".to_string(),
        NAVN_LES => "leser innlegget. Endrer ingenting".to_string(),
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

/// Formatet agentene skriver innhold i.
const MARKDOWN: &str = "Innholdet skrives som enkel Markdown, med en tom linje mellom blokkene: et avsnitt er ren tekst, en overskrift starter med «## » (eller «### » og «#### » for underoverskrifter), og et sitat starter med «> » (en siste linje «> — Navn» blir kilden). I teksten: **fet**, *kursiv* og [lenketekst](https://adresse). Lister, tabeller, kode og bilder finnes ikke: skriv punktene som avsnitt. Tittelen på innlegget er et eget felt, ikke en overskrift i innholdet.";

/// Verktøyene som utføres i vinduet der editoren er åpen.
const I_VINDUET: [&str; 11] = ["les_innlegg", "skriv_innlegg", "sett_inn", "endre_blokk", "flytt_blokk", "slett_blokk", "sett_felter", "lagre_utkast", "se_bilde", "rediger_bilde", "ny_versjon"];
/// Verktøyene som bare leser.
const LESER: [&str; 3] = ["les_innlegg", "les_vedlegg", "se_bilde"];

fn verktoy(bare_lese: bool) -> Value {
    let streng = |om: &str| json!({ "type": "string", "description": om });
    let alle = json!([
        {
            "name": "les_innlegg",
            "description": "Leser innlegget som er åpent i editoren: tittelen, utdraget, kategorien, statusen og blokkene. Hver blokk står på en linje som starter med id-en i hakeparentes, for eksempel «[b3kd9x2a] ## En overskrift». Et bilde står med nummeret i mediebiblioteket, for eksempel «(bilde #123. alt: …)». Id-ene brukes i de andre verktøyene. Les innlegget før du endrer det, og på nytt når brukeren har arbeidet i mellomtiden.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "skriv_innlegg",
            "description": format!("Skriver hele innholdet i innlegget på nytt, og erstatter alle blokkene som står der. Brukes til et førsteutkast, eller når hele teksten skal skrives om. Bilder og gallerier som står i innlegget, går tapt: bruk «endre_blokk» og «sett_inn» når innlegget har bilder som skal beholdes. Brukeren kan angre. {MARKDOWN}"),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "innhold": streng("Hele innholdet, som Markdown."),
                    "tittel": streng("Tittelen på innlegget. Utelat for å beholde den som står."),
                    "utdrag": streng("Utdraget (ingressen): én til to setninger som vises i lister og i søk. Utelat for å beholde det som står."),
                },
                "required": ["innhold"],
                "additionalProperties": false,
            },
        },
        {
            "name": "sett_inn",
            "description": format!("Setter inn nye blokker i innlegget, etter en blokk som står der. {MARKDOWN}"),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "etter": streng("Id-en til blokken de nye skal stå etter. «start» setter dem først, «slutt» sist."),
                    "innhold": streng("De nye blokkene, som Markdown."),
                },
                "required": ["etter", "innhold"],
                "additionalProperties": false,
            },
        },
        {
            "name": "endre_blokk",
            "description": format!("Endrer én blokk. For et avsnitt, en overskrift eller et sitat: gi «innhold» med den nye teksten. Blokken blir det innholdet sier, så et avsnitt kan bli en overskrift, eller deles i flere blokker. For et bilde: gi «alt» og «bildetekst». {MARKDOWN}"),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": streng("Id-en til blokken."),
                    "innhold": streng("Den nye teksten, som Markdown. Ikke for bilder."),
                    "alt": streng("Bare for bilder: alt-teksten, som beskriver bildet for den som ikke ser det."),
                    "bildetekst": streng("Bare for bilder: teksten som står under bildet."),
                },
                "required": ["id"],
                "additionalProperties": false,
            },
        },
        {
            "name": "flytt_blokk",
            "description": "Flytter en blokk til en annen plass i innlegget.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": streng("Id-en til blokken som flyttes."),
                    "etter": streng("Id-en til blokken den skal stå etter. «start» setter den først, «slutt» sist."),
                },
                "required": ["id", "etter"],
                "additionalProperties": false,
            },
        },
        {
            "name": "slett_blokk",
            "description": "Sletter én blokk fra innlegget. Brukeren kan angre.",
            "inputSchema": { "type": "object", "properties": { "id": streng("Id-en til blokken.") }, "required": ["id"], "additionalProperties": false },
        },
        {
            "name": "sett_felter",
            "description": "Setter feltene rundt innlegget: tittelen, utdraget og kategorien. Gi bare feltene som skal endres.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tittel": streng("Tittelen på innlegget."),
                    "utdrag": streng("Utdraget (ingressen): én til to setninger som vises i lister og i søk."),
                    "kategori": streng("Navnet på kategorien. Den må finnes i WordPress: «les_innlegg» viser dem som finnes."),
                },
                "additionalProperties": false,
            },
        },
        {
            "name": "lagre_utkast",
            "description": "Lagrer innlegget i WordPress. Et innlegg som ikke er publisert, lagres som utkast og blir ikke synlig for leserne. Et innlegg som alt er publisert, lagres ikke herfra: det gjør brukeren selv. Innlegget må ha et av sporene «Kommende arrangementer» eller «På huset» som kategori. Du kan ikke publisere. Et nytt innlegg du lagrer, står som et forslag med en stripe over: der velger brukeren sporet, og om det skal publiseres, ligge som utkast eller slettes.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "se_bilde",
            "description": "Viser deg et bilde i innlegget, så du kan se hva det viser. Du får bildet i inntil 1024 piksler, med størrelsen på originalen, alt-teksten og bildeteksten. Se alltid på et bilde før du beskriver, vurderer eller redigerer det.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": streng("Id-en til bildeblokken, slik «les_innlegg» viser den. «fremhevet» er det fremhevede bildet.") },
                "required": ["id"],
                "additionalProperties": false,
            },
        },
        {
            "name": "rediger_bilde",
            "description": "Redigerer et bilde i innlegget: roterer, speilvender, beskjærer, og justerer lys, kontrast, metning og filter. Det blir et nytt bilde i mediebiblioteket, som settes inn i blokken. Originalen står urørt, og brukeren kan angre. Rekkefølgen er speilvending, rotering, beskjæring og farge. Gi bare det som skal endres. Se på resultatet med «se_bilde» etterpå.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": streng("Id-en til bildeblokken."),
                    "roter": { "type": "integer", "enum": [0, 90, 180, 270], "description": "Grader med klokka." },
                    "speilvend": { "type": "boolean", "description": "Speilvend venstre mot høyre." },
                    "snu": { "type": "boolean", "description": "Snu opp ned." },
                    "utsnitt": {
                        "type": "object",
                        "description": "Beskjæringen, i prosent av bildet etter speilvending og rotering. x og y er hjørnet øverst til venstre.",
                        "properties": { "x": { "type": "number" }, "y": { "type": "number" }, "bredde": { "type": "number" }, "hoyde": { "type": "number" } },
                        "required": ["x", "y", "bredde", "hoyde"],
                        "additionalProperties": false,
                    },
                    "lys": { "type": "integer", "minimum": 50, "maximum": 150, "description": "Prosent. 100 er uendret." },
                    "kontrast": { "type": "integer", "minimum": 50, "maximum": 150, "description": "Prosent. 100 er uendret." },
                    "metning": { "type": "integer", "minimum": 0, "maximum": 200, "description": "Prosent. 100 er uendret, 0 er svart-hvitt." },
                    "filter": { "type": "string", "enum": ["Ingen", "Svart-hvitt", "Varm", "Kald", "Falmet"] },
                },
                "required": ["id"],
                "additionalProperties": false,
            },
        },
        {
            "name": "ny_versjon",
            "description": "Lager en ny versjon av innlegget som er åpent: en kopi med det samme innholdet, som åpnes i editoren. Originalen står urørt i WordPress. Alt du gjør etterpå, gjelder kopien. Kopien lagres som utkast først når den lagres. Brukeren ser den som «Ny versjon fra en agent» i en stripe over innlegget, og kan publisere den, beholde den som utkast eller slette den der.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        },
        {
            "name": "les_vedlegg",
            "description": "Leser en fil brukeren har lastet opp til samtalen. En linje «Vedlagt fil: <id>» i oppdraget er en slik fil. Svarer med teksten i fila: Word-dokumenter og PDF-er som Markdown, tekstfiler som de er. Et bilde får du som bilde.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": streng("Id-en som står etter «Vedlagt fil:», for eksempel 20261215-093000-utkast.") },
                "required": ["id"],
                "additionalProperties": false,
            },
        },
    ]);
    match alle {
        Value::Array(liste) => Value::Array(liste.into_iter().filter(|v| !bare_lese || v.get("name").and_then(Value::as_str).is_some_and(|n| LESER.contains(&n))).collect()),
        annet => annet,
    }
}

/// Navnene på verktøyene. Alle godkjennes uten spørsmål (`hugr::skriv_alt`).
pub fn verktoynavn(bare_lese: bool) -> Vec<String> {
    verktoy(bare_lese).as_array().map(|a| a.iter().filter_map(|v| v.get("name").and_then(Value::as_str).map(str::to_string)).collect()).unwrap_or_default()
}

pub async fn kall(State(app): State<Arc<App>>, Json(k): Json<Value>) -> Response {
    svar(&app, k, false).await
}

/// Tjeneren som bare leser (`/mcp/les`).
pub async fn kall_les(State(app): State<Arc<App>>, Json(k): Json<Value>) -> Response {
    svar(&app, k, true).await
}

async fn svar(app: &Arc<App>, k: Value, bare_lese: bool) -> Response {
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
        "tools/list" => Ok(json!({ "tools": verktoy(bare_lese) })),
        "tools/call" => {
            let navn = k.pointer("/params/name").and_then(Value::as_str).unwrap_or_default().to_string();
            let arg = k.pointer("/params/arguments").cloned().unwrap_or(Value::Null);
            let utfort = if bare_lese && !LESER.contains(&navn.as_str()) { None } else { utfor(app, &navn, &arg).await };
            match utfort {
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
        "se_bilde" => match app.bro.spor("se_bilde", arg).await {
            Ok(svar) => bilde_fra_vinduet(&svar),
            Err(grunn) => Verktoysvar::feil(grunn),
        },
        n if I_VINDUET.contains(&n) => match app.bro.spor(n, arg).await {
            Ok(svar) => Verktoysvar::ok(svar),
            Err(grunn) => Verktoysvar::feil(grunn),
        },
        _ => return None,
    })
}

/// Vinduet svarer på «se_bilde» med `{ "tekst", "type", "data" }`, der
/// `data` er bildefila i base64.
fn bilde_fra_vinduet(svar: &str) -> Verktoysvar {
    use base64::Engine;
    let v: Value = serde_json::from_str(svar).unwrap_or_default();
    let tekst = v["tekst"].as_str().unwrap_or_default().to_string();
    let slag = match v["type"].as_str() {
        Some("image/png") => "image/png",
        Some("image/gif") => "image/gif",
        Some("image/webp") => "image/webp",
        Some("image/jpeg") => "image/jpeg",
        _ => return Verktoysvar::feil("Bildet er i et format agentene ikke kan se."),
    };
    match base64::engine::general_purpose::STANDARD.decode(v["data"].as_str().unwrap_or_default()) {
        Ok(bytes) if !bytes.is_empty() => Verktoysvar { tekst, bilder: vec![(bytes, slag)], feilet: false },
        _ => Verktoysvar::feil("Editoren ga ikke bildet."),
    }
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

#[cfg(test)]
mod prover {
    use super::*;

    #[test]
    fn ingen_verktoy_publiserer_og_lesetjeneren_endrer_ikke() {
        let alle = verktoynavn(false);
        assert_eq!(alle.len(), 12);
        assert!(!alle.iter().any(|n| n.contains("publiser")));
        assert_eq!(verktoynavn(true), vec!["les_innlegg", "se_bilde", "les_vedlegg"]);
        // Alt som står i lista, kan utføres: i vinduet, eller her.
        for n in &alle {
            assert!(I_VINDUET.contains(&n.as_str()) || n == "les_vedlegg", "{n}");
        }
    }

    #[test]
    fn bildet_fra_vinduet_blir_et_bilde() {
        let s = bilde_fra_vinduet(r#"{"tekst":"Bildet #7.","type":"image/webp","data":"UklGRg=="}"#);
        assert!(!s.feilet);
        assert_eq!(s.tekst, "Bildet #7.");
        assert_eq!(s.bilder, vec![(b"RIFF".to_vec(), "image/webp")]);
        assert!(bilde_fra_vinduet(r#"{"tekst":"x","type":"image/svg+xml","data":"PHN2Zz4="}"#).feilet);
        assert!(bilde_fra_vinduet("ikke json").feilet);
    }
}

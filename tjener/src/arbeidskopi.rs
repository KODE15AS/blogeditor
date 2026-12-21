//! Arbeidskopiene: innlegget slik det står i editoren akkurat nå.
//!
//! WordPress er fasit for innleggene. Arbeidskopien er det som ikke er
//! lagret der ennå, og den skrives mens brukeren arbeider. Lukkes
//! vinduet, eller faller nettet, står innlegget her til neste gang.
//! En arbeidskopi er én fil i `data/innlegg/`.

use std::{path::PathBuf, sync::Arc};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};

use crate::{
    api::{Feil, Svar},
    App,
};

fn mappe(app: &App) -> PathBuf {
    app.o.data.join("innlegg")
}

fn fil(app: &App, nokkel: &str) -> Result<PathBuf, Feil> {
    let gyldig = !nokkel.is_empty() && nokkel.len() <= 60 && nokkel.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !gyldig {
        return Err(Feil(StatusCode::BAD_REQUEST, "Ugyldig navn på arbeidskopien.".into()));
    }
    Ok(mappe(app).join(format!("{nokkel}.json")))
}

/// Arbeidskopiene, de sist endrede først. Bare det lista viser.
pub async fn liste(State(app): State<Arc<App>>) -> Svar<Vec<Value>> {
    let mut ut: Vec<(i64, Value)> = Vec::new();
    if let Ok(poster) = std::fs::read_dir(mappe(&app)) {
        for p in poster.flatten() {
            let sti = p.path();
            let Some(nokkel) = sti.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".json")).map(str::to_string) else { continue };
            let Some(v) = std::fs::read_to_string(&sti).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
            let endret = v.get("endret").and_then(Value::as_i64).unwrap_or(0);
            ut.push((
                endret,
                json!({
                    "nokkel": nokkel,
                    "tittel": v.get("tittel").cloned().unwrap_or(Value::Null),
                    "wpId": v.get("wpId").cloned().unwrap_or(Value::Null),
                    "status": v.get("status").cloned().unwrap_or(Value::Null),
                    "ulagret": v.get("ulagret").cloned().unwrap_or(Value::Bool(false)),
                    "kategorier": v.get("kategorier").cloned().unwrap_or_else(|| json!([])),
                    "endret": endret,
                }),
            ));
        }
    }
    ut.sort_by_key(|(endret, _)| -endret);
    Ok(Json(ut.into_iter().map(|(_, v)| v).collect()))
}

pub async fn les(State(app): State<Arc<App>>, Path(nokkel): Path<String>) -> Svar<Value> {
    let sti = fil(&app, &nokkel)?;
    let tekst = tokio::fs::read_to_string(&sti).await.map_err(|_| Feil(StatusCode::NOT_FOUND, "Fant ikke arbeidskopien.".into()))?;
    serde_json::from_str(&tekst).map(Json).map_err(|e| Feil(StatusCode::INTERNAL_SERVER_ERROR, format!("Arbeidskopien lot seg ikke lese: {e}")))
}

pub async fn skriv(State(app): State<Arc<App>>, Path(nokkel): Path<String>, Json(innlegg): Json<Value>) -> Svar<Value> {
    let sti = fil(&app, &nokkel)?;
    if !innlegg.is_object() {
        return Err(Feil(StatusCode::BAD_REQUEST, "Arbeidskopien må være et objekt.".into()));
    }
    let skrevet = async {
        tokio::fs::create_dir_all(mappe(&app)).await?;
        // Skrives ved siden av og byttes inn, så en halv fil aldri blir stående.
        let ved_siden = sti.with_extension("json.ny");
        tokio::fs::write(&ved_siden, serde_json::to_vec(&innlegg)?).await?;
        tokio::fs::rename(&ved_siden, &sti).await?;
        anyhow::Ok(())
    };
    skrevet.await.map_err(|e| Feil(StatusCode::INTERNAL_SERVER_ERROR, format!("Arbeidskopien lot seg ikke lagre: {e}")))?;
    Ok(Json(json!({ "lagret": true })))
}

pub async fn slett(State(app): State<Arc<App>>, Path(nokkel): Path<String>) -> Svar<Value> {
    let sti = fil(&app, &nokkel)?;
    let _ = tokio::fs::remove_file(&sti).await;
    Ok(Json(json!({ "slettet": true })))
}

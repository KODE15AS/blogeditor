//! Veien til WordPress. Innleggene og bildene eies av WordPress, og
//! Blogeditor når dem bare gjennom REST-API-et (`/wp-json/wp/v2/`).
//! Nettleseren snakker aldri med WordPress selv: flaten kaller
//! `/api/wp/…` her, og tjeneren sender kallet videre.
//!
//! Kallet går over Øst-Vest, gjennom rutr-gateway (norm «rutr»). Det er
//! ingen hemmelighet mellom Blogeditor og WordPress (norm «kontoer»):
//! rutr ser hvilket nett kallet kommer fra, og setter `X-Rutr-Drengr:
//! blogeditor` på det. WordPress stoler på den overskriften bare når
//! kallet kommer fra rutr (`wordpress/blogeditor-bro.php`). Blogeditor
//! setter den aldri selv.
//!
//! Det Blogeditor sier, er hvem personen er: `X-Blogeditor-Bruker` er
//! e-posten til den som er logget inn. Kallet gjelder da som den
//! personens bruker i WordPress, med de rettighetene brukeren har der.
//!
//! Bare det editoren trenger, sendes videre: innlegg, media, kategorier,
//! stikkord og «meg». Alt annet i WordPress er stengt herfra.

use std::{sync::Arc, time::Duration};

use axum::{
    body::Bytes,
    extract::{Path, RawQuery, State},
    http::{header, HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use crate::App;

/// Det største bildet som tas imot.
pub const MAKS_BYTES: usize = 64 * 1024 * 1024;

fn feil(status: StatusCode, melding: impl Into<String>) -> Response {
    (status, Json(json!({ "feil": melding.into() }))).into_response()
}

fn er_tall(s: &str) -> bool {
    !s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_digit())
}

/// Slipper kallet gjennom til WordPress?
pub fn tillatt(metode: &Method, sti: &str, sporring: &str) -> bool {
    let deler: Vec<&str> = sti.split('/').collect();
    let les = metode == Method::GET;
    let skriv = metode == Method::POST;
    match deler.as_slice() {
        ["users", "me"] | ["settings"] => les,
        ["posts"] | ["categories"] | ["tags"] | ["media"] => les || skriv,
        ["posts", id] => {
            // Sletting er papirkurven. `force` sletter for godt, og er stengt.
            er_tall(id) && (les || skriv || (metode == Method::DELETE && !sporring.contains("force")))
        }
        ["media", id] | ["categories", id] | ["tags", id] => er_tall(id) && (les || skriv),
        // Beskjæring: WordPress lager et nytt bilde av det gamle.
        ["media", id, "edit"] => er_tall(id) && skriv,
        _ => false,
    }
}

pub async fn videre(State(app): State<Arc<App>>, Path(sti): Path<String>, RawQuery(sporring): RawQuery, metode: Method, h: HeaderMap, kropp: Bytes) -> Response {
    let sporring = sporring.unwrap_or_default();
    if !tillatt(&metode, &sti, &sporring) {
        return feil(StatusCode::FORBIDDEN, "Blogeditor sender ikke dette kallet til WordPress.");
    }
    if app.o.wp_base.is_empty() {
        return feil(StatusCode::SERVICE_UNAVAILABLE, "Blogeditor er ikke koblet til WordPress ennå (WORDPRESS_BASE er ikke satt).");
    }
    let bruker = crate::tailscale_bruker(&h);
    if bruker.is_empty() {
        return feil(StatusCode::FORBIDDEN, "Blogeditor vet ikke hvem du er, og kan ikke kalle WordPress for deg.");
    }
    let maal = format!("{}/wp-json/wp/v2/{sti}{}", app.o.wp_base.trim_end_matches('/'), if sporring.is_empty() { String::new() } else { format!("?{sporring}") });
    let mut ut = app
        .http
        .request(metode, maal)
        .timeout(Duration::from_secs(180))
        .header("X-Blogeditor-Bruker", bruker)
        .header(header::ACCEPT, "application/json");
    for navn in [header::CONTENT_TYPE, header::CONTENT_DISPOSITION] {
        if let Some(v) = h.get(&navn) {
            ut = ut.header(navn, v);
        }
    }
    let svar = match ut.body(kropp).send().await {
        Ok(s) => s,
        Err(e) => return feil(StatusCode::BAD_GATEWAY, format!("Får ikke kontakt med WordPress: {}", rot(&e))),
    };
    let status = StatusCode::from_u16(svar.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let mut hoder = HeaderMap::new();
    for navn in ["x-wp-total", "x-wp-totalpages"] {
        if let Some(v) = svar.headers().get(navn) {
            if let (Ok(n), Ok(v)) = (header::HeaderName::from_bytes(navn.as_bytes()), header::HeaderValue::from_bytes(v.as_bytes())) {
                hoder.insert(n, v);
            }
        }
    }
    let json = svar.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.contains("json"));
    let bytes = match svar.bytes().await {
        Ok(b) => b,
        Err(e) => return feil(StatusCode::BAD_GATEWAY, format!("Svaret fra WordPress ble brutt: {}", rot(&e))),
    };
    if !json {
        // Svaret kom ikke fra REST-API-et. Oftest er det rutr-gateway som
        // ikke slapp kallet gjennom, og sier hvorfor i en kort tekst.
        return feil(StatusCode::BAD_GATEWAY, uten_json(status, &bytes));
    }
    hoder.insert(header::CONTENT_TYPE, header::HeaderValue::from_static("application/json"));
    (status, hoder, bytes).into_response()
}

/// Meldingen når svaret ikke er JSON. En kort tekst på én linje (slik
/// rutr-gateway svarer) tas med. En feilside i HTML gjør det ikke.
fn uten_json(status: StatusCode, kropp: &[u8]) -> String {
    let tekst = String::from_utf8_lossy(kropp);
    let tekst = tekst.trim();
    let kort = !tekst.is_empty() && tekst.chars().count() <= 200 && !tekst.contains('\n') && !tekst.starts_with('<');
    match (status.as_u16(), kort) {
        (403, true) => format!("rutr-gateway slapp ikke kallet gjennom til WordPress: {tekst}"),
        (kode, true) => format!("WordPress svarte ikke med JSON (status {kode}): {tekst}"),
        (kode, false) => format!("WordPress svarte ikke med JSON (status {kode})."),
    }
}

/// Den innerste grunnen til en feil fra reqwest.
fn rot(e: &reqwest::Error) -> String {
    let mut kilde: &dyn std::error::Error = e;
    while let Some(neste) = kilde.source() {
        kilde = neste;
    }
    kilde.to_string()
}

#[cfg(test)]
mod prover {
    use super::*;

    #[test]
    fn bare_det_editoren_trenger_slipper_gjennom() {
        let ja = [
            (Method::GET, "posts", "status=any"),
            (Method::POST, "posts", ""),
            (Method::GET, "posts/12", "context=edit"),
            (Method::POST, "posts/12", ""),
            (Method::DELETE, "posts/12", ""),
            (Method::POST, "media", ""),
            (Method::POST, "media/7/edit", ""),
            (Method::GET, "categories", "per_page=100"),
            (Method::POST, "categories", ""),
            (Method::GET, "users/me", "context=edit"),
        ];
        for (m, sti, q) in ja {
            assert!(tillatt(&m, sti, q), "{m} {sti}");
        }
        let nei = [
            (Method::DELETE, "posts/12", "force=true"),
            (Method::GET, "users", ""),
            (Method::GET, "users/1", ""),
            (Method::POST, "users", ""),
            (Method::POST, "settings", ""),
            (Method::GET, "plugins", ""),
            (Method::GET, "pages", ""),
            (Method::DELETE, "media/7", ""),
            (Method::GET, "posts/12/../../users", ""),
            (Method::GET, "posts/abc", ""),
            (Method::PUT, "posts/12", ""),
        ];
        for (m, sti, q) in nei {
            assert!(!tillatt(&m, sti, q), "{m} {sti}");
        }
    }

    #[test]
    fn svar_uten_json_sier_hva_rutr_svarte() {
        assert_eq!(uten_json(StatusCode::FORBIDDEN, b"Ingen tilgang for ukjent.\n"), "rutr-gateway slapp ikke kallet gjennom til WordPress: Ingen tilgang for ukjent.");
        assert_eq!(uten_json(StatusCode::NOT_FOUND, b"Ingen rute."), "WordPress svarte ikke med JSON (status 404): Ingen rute.");
        assert_eq!(uten_json(StatusCode::BAD_GATEWAY, b"<html><body>502</body></html>"), "WordPress svarte ikke med JSON (status 502).");
        assert_eq!(uten_json(StatusCode::FOUND, b""), "WordPress svarte ikke med JSON (status 302).");
    }
}

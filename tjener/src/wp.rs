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
//! e-posten fra Kontakter (eller Tailscale), `X-Blogeditor-Navn` navnet i
//! Kontakter i base64, og `X-Blogeditor-Person` den faste id-en
//! (`kontakter:<sub>`). Kallet gjelder som personens egen bruker i
//! WordPress, som broen lager første gang og gir navnet fra Kontakter
//! (Jørn 21.12.2026).
//!
//! Før noe publiseres, spørres Kontakter ferskt om personen fortsatt har
//! `blogeditor:redigere` (`innlogging.rs`). Det gjelder også å oppdatere et publisert innlegg.
//!
//! Bare det editoren trenger, sendes videre: innlegg, media, kategorier,
//! stikkord og «meg». Alt annet i WordPress er stengt herfra.

use std::{sync::Arc, time::Duration};

use axum::{
    body::Bytes,
    extract::{Extension, Path, RawQuery, State},
    http::{header, HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use base64::{engine::general_purpose::STANDARD, Engine};

use crate::{
    innlogging::{Kilde, Person},
    App,
};

/// Overskriftene som sier hvem personen er.
/// Navnet sendes bare når det kommer fra Kontakter. Gjennom Tailscale er
/// det e-posten, og skal ikke bli visningsnavnet i WordPress.
fn hvem(ut: reqwest::RequestBuilder, p: &Person) -> reqwest::RequestBuilder {
    let ut = ut.header("X-Blogeditor-Bruker", &p.epost).header("X-Blogeditor-Person", &p.id);
    match p.kilde {
        Kilde::Kontakter => ut.header("X-Blogeditor-Navn", STANDARD.encode(p.navn.as_bytes())),
        Kilde::Tailscale => ut,
    }
}

const UTEN_EPOST: &str = "Kontakter har ingen e-post for deg, og WordPress kjenner deg igjen på den. Be Jørn legge den inn i Kontakter.";

/// Publiserer kallet innlegget (nå eller på et tidspunkt)?
pub fn publiserer(metode: &Method, sti: &str, kropp: &[u8]) -> bool {
    let innlegg = sti == "posts" || sti.strip_prefix("posts/").is_some_and(er_tall);
    if metode != Method::POST || !innlegg {
        return false;
    }
    serde_json::from_slice::<serde_json::Value>(kropp).is_ok_and(|v| matches!(v["status"].as_str(), Some("publish" | "future")))
}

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
        // Hvem som sist lagret innlegget, når det er endret utenom Blogeditor.
        ["posts", id, "revisions"] => er_tall(id) && les,
        // Navnet på den, og ingenting annet om brukeren.
        ["users", id] => er_tall(id) && les && sporring == "_fields=name",
        // Beskjæring: WordPress lager et nytt bilde av det gamle.
        ["media", id, "edit"] => er_tall(id) && skriv,
        _ => false,
    }
}

pub async fn videre(State(app): State<Arc<App>>, Extension(p): Extension<Person>, Path(sti): Path<String>, RawQuery(sporring): RawQuery, metode: Method, h: HeaderMap, kropp: Bytes) -> Response {
    let sporring = sporring.unwrap_or_default();
    if !tillatt(&metode, &sti, &sporring) {
        return feil(StatusCode::FORBIDDEN, "Blogeditor sender ikke dette kallet til WordPress.");
    }
    if app.o.wp_base.is_empty() {
        return feil(StatusCode::SERVICE_UNAVAILABLE, "Blogeditor er ikke koblet til WordPress ennå (WORDPRESS_BASE er ikke satt).");
    }
    if p.epost.is_empty() {
        return feil(StatusCode::FORBIDDEN, UTEN_EPOST);
    }
    if publiserer(&metode, &sti, &kropp) && !crate::innlogging::kan_publisere(&app, &h, &p).await {
        return feil(StatusCode::FORBIDDEN, "Du har ikke rettigheten til å publisere på kode15.no. Lagre som utkast, og be Jørn om rollen.");
    }
    let maal = format!("{}/wp-json/wp/v2/{sti}{}", app.o.wp_base.trim_end_matches('/'), if sporring.is_empty() { String::new() } else { format!("?{sporring}") });
    let mut ut = hvem(app.http.request(metode, maal).timeout(Duration::from_secs(180)), &p).header(header::ACCEPT, "application/json");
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

/// Er adressen en fil WordPress har lastet opp? Bare den hentes for flaten.
fn er_opplastet(adresse: &str) -> bool {
    reqwest::Url::parse(adresse).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.query().is_none() && u.path().contains("/wp-content/uploads/") && !u.path().contains(".."))
}

/// Selve bildefila til et bilde i mediebiblioteket. WordPress gir ikke
/// filene med CORS, så nettleseren kan ikke lese pikslene i dem selv. Det
/// trengs for lys, kontrast og filtre. Adressen er den WordPress oppgir
/// for bildet, som brukeren som er logget inn.
///
/// `?storrelse=large` gir en av størrelsene WordPress har laget, når den
/// finnes: agentene ser bildet i 1024 piksler (`se_bilde`).
pub async fn bilde(State(app): State<Arc<App>>, Extension(p): Extension<Person>, Path(id): Path<String>, RawQuery(sporring): RawQuery) -> Response {
    if !er_tall(&id) {
        return feil(StatusCode::NOT_FOUND, "Ukjent bilde.");
    }
    if p.epost.is_empty() {
        return feil(StatusCode::FORBIDDEN, UTEN_EPOST);
    }
    let storrelse = sporring.as_deref().and_then(|q| q.strip_prefix("storrelse=")).filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')).map(str::to_string);
    let maal = format!("{}/wp-json/wp/v2/media/{id}?_fields=source_url,media_type,media_details", app.o.wp_base.trim_end_matches('/'));
    let om: serde_json::Value = match hvem(app.http.get(maal).timeout(Duration::from_secs(30)), &p).header(header::ACCEPT, "application/json").send().await {
        Ok(s) if s.status().is_success() => s.json().await.unwrap_or_default(),
        Ok(s) => return feil(StatusCode::BAD_GATEWAY, format!("WordPress ga ikke bildet (status {}).", s.status().as_u16())),
        Err(e) => return feil(StatusCode::BAD_GATEWAY, format!("Får ikke kontakt med WordPress: {}", rot(&e))),
    };
    let adresse = storrelse
        .and_then(|s| om["media_details"]["sizes"][s.as_str()]["source_url"].as_str())
        .or_else(|| om["source_url"].as_str())
        .unwrap_or_default();
    if om["media_type"] != "image" || !er_opplastet(adresse) {
        return feil(StatusCode::BAD_GATEWAY, "WordPress oppga ikke en bildefil for bildet.");
    }
    let adresse = match (app.o.wp_filer.is_empty(), reqwest::Url::parse(adresse)) {
        (false, Ok(u)) => format!("{}{}", app.o.wp_filer.trim_end_matches('/'), u.path()),
        _ => adresse.to_string(),
    };
    let svar = match app.http.get(&adresse).timeout(Duration::from_secs(120)).send().await {
        Ok(s) => s,
        Err(e) => return feil(StatusCode::BAD_GATEWAY, format!("Får ikke hentet bildefila: {}", rot(&e))),
    };
    let type_ = svar.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
    if !svar.status().is_success() || !type_.starts_with("image/") || !er_opplastet(svar.url().as_str()) {
        return feil(StatusCode::BAD_GATEWAY, format!("Får ikke hentet bildefila (status {}).", svar.status().as_u16()));
    }
    if svar.content_length().is_some_and(|n| n as usize > MAKS_BYTES) {
        return feil(StatusCode::BAD_GATEWAY, "Bildefila er større enn Blogeditor tar imot.");
    }
    match svar.bytes().await {
        Ok(b) if b.len() <= MAKS_BYTES => ([(header::CONTENT_TYPE, type_), (header::CACHE_CONTROL, "private, max-age=300".to_string())], b).into_response(),
        Ok(_) => feil(StatusCode::BAD_GATEWAY, "Bildefila er større enn Blogeditor tar imot."),
        Err(e) => feil(StatusCode::BAD_GATEWAY, format!("Bildefila ble brutt underveis: {}", rot(&e))),
    }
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
    fn hva_som_publiserer() {
        assert!(publiserer(&Method::POST, "posts", br#"{"status":"publish","title":"x"}"#));
        assert!(publiserer(&Method::POST, "posts/12", br#"{"status":"future"}"#));
        assert!(!publiserer(&Method::POST, "posts/12", br#"{"status":"draft"}"#));
        assert!(!publiserer(&Method::POST, "posts/12", br#"{"title":"x"}"#));
        assert!(!publiserer(&Method::POST, "media", br#"{"status":"publish"}"#));
        assert!(!publiserer(&Method::GET, "posts/12", br#"{"status":"publish"}"#));
        assert!(!publiserer(&Method::POST, "posts/12/revisions", br#"{"status":"publish"}"#));
    }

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
            (Method::GET, "posts/12/revisions", "per_page=1"),
            (Method::GET, "users/2", "_fields=name"),
        ];
        for (m, sti, q) in ja {
            assert!(tillatt(&m, sti, q), "{m} {sti}");
        }
        let nei = [
            (Method::DELETE, "posts/12", "force=true"),
            (Method::GET, "users", ""),
            (Method::GET, "users/1", ""),
            (Method::GET, "users/1", "_fields=name,email"),
            (Method::GET, "users/1", "context=edit&_fields=name"),
            (Method::POST, "users/1", "_fields=name"),
            (Method::POST, "users", ""),
            (Method::POST, "settings", ""),
            (Method::GET, "plugins", ""),
            (Method::GET, "pages", ""),
            (Method::DELETE, "media/7", ""),
            (Method::GET, "posts/12/../../users", ""),
            (Method::GET, "posts/abc", ""),
            (Method::PUT, "posts/12", ""),
            (Method::POST, "posts/12/revisions", ""),
            (Method::DELETE, "posts/12/revisions", ""),
        ];
        for (m, sti, q) in nei {
            assert!(!tillatt(&m, sti, q), "{m} {sti}");
        }
    }

    #[test]
    fn bare_opplastede_filer_hentes() {
        assert!(er_opplastet("https://kode15.no/wp-content/uploads/2026/12/kjokken.png"));
        for nei in [
            "https://kode15.no/wp-json/wp/v2/users",
            "https://kode15.no/wp-content/uploads/../../wp-config.php",
            "https://kode15.no/wp-content/uploads/a.png?x=1",
            "file:///wp-content/uploads/a.png",
            "ikke en adresse",
        ] {
            assert!(!er_opplastet(nei), "{nei}");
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

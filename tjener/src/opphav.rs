//! Vern mot kall fra andre sider enn Blogeditor selv.
//!
//! Adgangen følger nettleseren til brukeren. Da kan en hvilken som helst
//! side brukeren har åpen, sende et kall hit i brukerens navn: en fremmed
//! side på internett, websiden til Prosjektet på sin egen port, eller en
//! opplastet fil som vises i en fane. Siden får ikke lese svaret, men
//! kallet blir utført.
//!
//! Nettleseren sier hvor et kall kommer fra i `Origin`, og en side kan
//! ikke endre den. Regelen:
//!
//! - Kall som bare leser (`GET`, `HEAD`, `OPTIONS`), slipper inn. Ingen
//!   av dem endrer noe i Blogeditor.
//! - Kall som endrer noe, og WebSocket, slipper bare inn når `Origin` er
//!   adressen kallet selv kom til (`Host`, eller `X-Forwarded-Host` bak
//!   en proxy).
//! - Uten `Origin` er det ikke en side i en nettleser som kaller, men
//!   `curl`, Zoo Code eller en prøve. De slipper inn som før.
//!
//! Websiden til Prosjektet under `/web/` har samme adresse som Blogeditor.
//! Den stoppes ikke av dette.

use axum::http::{header, HeaderMap, Method};

/// Sant når kallet kommer fra en annen side enn Blogeditor selv, og
/// skal avvises.
pub fn fremmed(metode: &Method, h: &HeaderMap) -> bool {
    let websocket = h.get(header::UPGRADE).is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"websocket"));
    let leser = metode == Method::GET || metode == Method::HEAD || metode == Method::OPTIONS;
    if leser && !websocket {
        return false;
    }
    let Some(origin) = h.get(header::ORIGIN) else {
        // En nettleser som lar `Origin` være, sier likevel fra her.
        return h.get("sec-fetch-site").is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"cross-site"));
    };
    let Some((uten_port, med_port)) = origin.to_str().ok().and_then(vert_i_origin) else {
        return true;
    };
    !egne_verter(h).any(|v| v == uten_port || v == med_port)
}

/// Verten i `Origin`, skrevet på to måter: slik nettleseren skriver den
/// (uten standardporten), og med porten satt. `None` for `null` og alt
/// som ikke er en adresse på http eller https.
fn vert_i_origin(origin: &str) -> Option<(String, String)> {
    let (skjema, vert) = origin.trim().split_once("://")?;
    let standard = match skjema.to_ascii_lowercase().as_str() {
        "https" => "443",
        "http" => "80",
        _ => return None,
    };
    let vert = vert.to_ascii_lowercase();
    if vert.is_empty() || vert.contains(['/', '?', '#', '@', ' ']) {
        return None;
    }
    // En IPv6-adresse har kolon i seg selv, og porten står etter klammen.
    let har_port = vert.rsplit_once(':').is_some_and(|(_, p)| !p.contains(']') && !p.is_empty());
    if har_port {
        let uten = vert.strip_suffix(&format!(":{standard}")).unwrap_or(&vert).to_string();
        Some((uten, vert))
    } else {
        let med = format!("{vert}:{standard}");
        Some((vert, med))
    }
}

/// Adressene kallet kom til: `Host`, og `X-Forwarded-Host` når en proxy
/// står foran.
fn egne_verter(h: &HeaderMap) -> impl Iterator<Item = String> + '_ {
    [header::HOST.as_str(), "x-forwarded-host"]
        .into_iter()
        .flat_map(|navn| h.get_all(navn))
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(|v| v.trim().to_ascii_lowercase())
        .filter(|v| !v.is_empty())
}

#[cfg(test)]
mod prover {
    use super::*;

    const BLOGEDITOR: &str = "cadify104raven.tail14de1b.ts.net:8445";

    fn hode(par: &[(&str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (navn, verdi) in par {
            h.append(axum::http::HeaderName::from_bytes(navn.as_bytes()).unwrap(), verdi.parse().unwrap());
        }
        h
    }

    #[test]
    fn egen_side_slipper_inn() {
        let h = hode(&[("host", BLOGEDITOR), ("origin", "https://cadify104raven.tail14de1b.ts.net:8445")]);
        assert!(!fremmed(&Method::POST, &h));
        assert!(!fremmed(&Method::DELETE, &h));
        assert!(!fremmed(&Method::PUT, &h));
    }

    #[test]
    fn fremmed_side_avvises() {
        let h = hode(&[("host", BLOGEDITOR), ("origin", "https://eksempel.no")]);
        assert!(fremmed(&Method::POST, &h));
        assert!(fremmed(&Method::DELETE, &h));
    }

    #[test]
    fn websiden_paa_egen_port_avvises() {
        // Samme vert, annen port: websiden til Prosjektet (8446).
        let h = hode(&[("host", BLOGEDITOR), ("origin", "https://cadify104raven.tail14de1b.ts.net:8446")]);
        assert!(fremmed(&Method::POST, &h));
        // Nettleseren til agentene, inne i containeren.
        let h = hode(&[("host", "127.0.0.1:8500"), ("origin", "http://127.0.0.1:8501")]);
        assert!(fremmed(&Method::POST, &h));
    }

    #[test]
    fn fil_i_sandkasse_avvises() {
        let h = hode(&[("host", BLOGEDITOR), ("origin", "null")]);
        assert!(fremmed(&Method::POST, &h));
    }

    #[test]
    fn lesing_slipper_inn_uansett() {
        let h = hode(&[("host", BLOGEDITOR), ("origin", "https://eksempel.no"), ("sec-fetch-site", "cross-site")]);
        assert!(!fremmed(&Method::GET, &h));
        assert!(!fremmed(&Method::HEAD, &h));
    }

    #[test]
    fn websocket_fra_fremmed_side_avvises() {
        let h = hode(&[("host", BLOGEDITOR), ("upgrade", "WebSocket"), ("origin", "https://eksempel.no")]);
        assert!(fremmed(&Method::GET, &h));
        let h = hode(&[("host", BLOGEDITOR), ("upgrade", "websocket"), ("origin", "https://cadify104raven.tail14de1b.ts.net:8445")]);
        assert!(!fremmed(&Method::GET, &h));
    }

    #[test]
    fn uten_origin_er_det_ikke_en_side() {
        // curl, Zoo Code og prøvene.
        assert!(!fremmed(&Method::POST, &hode(&[("host", "127.0.0.1:8500")])));
        // En nettleser som lar Origin være, sier likevel fra.
        assert!(fremmed(&Method::POST, &hode(&[("host", BLOGEDITOR), ("sec-fetch-site", "cross-site")])));
        assert!(!fremmed(&Method::POST, &hode(&[("host", BLOGEDITOR), ("sec-fetch-site", "same-origin")])));
    }

    #[test]
    fn bak_proxy_gjelder_adressen_utenfra() {
        let h = hode(&[("host", "blogeditor:8500"), ("x-forwarded-host", "blogeditor.kode15.app"), ("origin", "https://blogeditor.kode15.app")]);
        assert!(!fremmed(&Method::POST, &h));
        let h = hode(&[("host", "blogeditor:8500"), ("x-forwarded-host", "blogeditor.kode15.app"), ("origin", "https://kontakter.kode15.app")]);
        assert!(fremmed(&Method::POST, &h));
    }

    #[test]
    fn standardporten_kan_staa_eller_mangle() {
        let h = hode(&[("host", "blogeditor.kode15.app:443"), ("origin", "https://blogeditor.kode15.app")]);
        assert!(!fremmed(&Method::POST, &h));
        let h = hode(&[("host", "blogeditor.kode15.app"), ("origin", "https://blogeditor.kode15.app:443")]);
        assert!(!fremmed(&Method::POST, &h));
        let h = hode(&[("host", "BLOGEDITOR.kode15.app"), ("origin", "https://blogeditor.KODE15.app")]);
        assert!(!fremmed(&Method::POST, &h));
        // http på 443 er ikke standardporten for http.
        let h = hode(&[("host", "blogeditor.kode15.app"), ("origin", "http://blogeditor.kode15.app:443")]);
        assert!(fremmed(&Method::POST, &h));
    }

    #[test]
    fn rar_origin_avvises() {
        for o in ["", "blogeditor.kode15.app", "file://", "chrome-extension://abc", "https://", "https://a@blogeditor.kode15.app"] {
            let h = hode(&[("host", "blogeditor.kode15.app"), ("origin", o)]);
            assert!(fremmed(&Method::POST, &h), "{o} slapp inn");
        }
    }
}

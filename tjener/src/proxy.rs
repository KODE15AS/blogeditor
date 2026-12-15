//! Sender `/ide/` videre til code-server, som lytter inne i containeren,
//! og `/web/` til containeren til Prosjektet. Da har Ravnkodr én
//! adresse. code-server bruker relative stier og virker under et
//! prefiks uten videre. Websiden har i tillegg sin egen port
//! (`web_rot`), der den ligger på roten.

use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
};
use hyper_util::rt::TokioIo;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use crate::App;

/// Overskrifter som gjelder ett ledd og ikke sendes videre.
fn ett_ledd(navn: &HeaderName) -> bool {
    matches!(navn.as_str(), "connection" | "keep-alive" | "proxy-authenticate" | "proxy-authorization" | "te" | "trailer" | "transfer-encoding" | "upgrade")
}

fn starter() -> Response {
    venter("Editoren starter …")
}

/// Siden som vises til det bak svarer. Den laster seg selv på nytt.
fn venter(tekst: &str) -> Response {
    (
        StatusCode::BAD_GATEWAY,
        Html(format!("<!doctype html><html lang=\"nb\"><meta charset=\"utf-8\"><meta http-equiv=\"refresh\" content=\"1\"><body style=\"font-family:sans-serif;color:#525D65;background:#F7F4EF;padding:2rem\">{tekst}</body></html>")),
    )
        .into_response()
}

pub async fn ide(State(app): State<Arc<App>>, foresporsel: Request) -> Response {
    let vert = app.o.ide.clone();
    videre(&app, foresporsel, "/ide", &vert, false).await.unwrap_or_else(starter)
}

/// Sender `/web/` videre til containeren til Prosjektet som er åpent.
/// Websiden vises til høyre for samtalen.
///
/// Prosjektet får stien uten `/web` foran, og `X-Forwarded-Prefix`
/// sier hva som er tatt bort. En side som bruker relative adresser,
/// virker både her og på sin egen adresse.
pub async fn web(State(app): State<Arc<App>>, foresporsel: Request) -> Response {
    let Some(vert) = app.t.lock().await.web.as_ref().map(|w| w.maal.clone()) else {
        return (StatusCode::SERVICE_UNAVAILABLE, "Prosjektet har ingen webside som kjører.\n").into_response();
    };
    videre(&app, foresporsel, "/web", &vert, true).await.unwrap_or_else(|| venter("Websiden starter …"))
}

/// Websiden på sin egen adresse: en egen port, der hele stien går til
/// containeren til Prosjektet som er åpent. Siden ligger da på roten,
/// slik den gjør i drift, og kan ikke lese svarene fra API-et til
/// Ravnkodr. Til en egen fane ved siden av Ravnkodr.
pub async fn web_rot(State(app): State<Arc<App>>, foresporsel: Request) -> Response {
    let Some(vert) = app.t.lock().await.web.as_ref().map(|w| w.maal.clone()) else {
        return venter("Prosjektet som er åpent i Ravnkodr, har ingen webside som kjører. Siden prøver igjen …");
    };
    videre(&app, foresporsel, "", &vert, true).await.unwrap_or_else(|| venter("Websiden starter …"))
}

/// Sender forespørselen til `vert` uten `prefiks` foran stien. `None`
/// når det bak ikke svarer.
async fn videre(app: &App, foresporsel: Request, prefiks: &'static str, vert: &str, er_web: bool) -> Option<Response> {
    let sti = foresporsel.uri().path().strip_prefix(prefiks).unwrap_or("/");
    let sporring = foresporsel.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    if sti.is_empty() {
        return Some(Redirect::temporary(&format!("{prefiks}/{sporring}")).into_response());
    }
    let maal = format!("{sti}{sporring}");
    let oppgradering = foresporsel.headers().get(header::UPGRADE).is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"websocket"));
    if oppgradering {
        return oppgrader(vert, foresporsel, &maal).await.ok();
    }
    let (deler, kropp) = foresporsel.into_parts();
    let mut ut = app.ide_http.request(deler.method.clone(), format!("http://{vert}{maal}"));
    for (navn, verdi) in &deler.headers {
        if !ett_ledd(navn) {
            ut = ut.header(navn, verdi);
        }
    }
    if er_web && !prefiks.is_empty() {
        ut = ut.header("x-forwarded-prefix", prefiks);
    }
    if deler.headers.contains_key(header::CONTENT_LENGTH) || deler.headers.contains_key(header::TRANSFER_ENCODING) {
        ut = ut.body(reqwest::Body::wrap_stream(kropp.into_data_stream()));
    }
    let svar = ut.send().await.ok()?;
    let mut bygger = Response::builder().status(svar.status());
    for (navn, verdi) in svar.headers() {
        if ett_ledd(navn) {
            continue;
        }
        // En omdirigering til en sti på Prosjektets egen adresse skal
        // bli stående under prefikset.
        if er_web && navn == header::LOCATION {
            if let Some(sti) = verdi.to_str().ok().filter(|v| v.starts_with('/') && !v.starts_with("//")) {
                bygger = bygger.header(navn, format!("{prefiks}{sti}"));
                continue;
            }
        }
        bygger = bygger.header(navn, verdi);
    }
    // Websiden er under arbeid: nettleseren skal spørre på nytt hver
    // gang, hvis ikke Prosjektet selv sier noe annet.
    if er_web && !svar.headers().contains_key(header::CACHE_CONTROL) {
        bygger = bygger.header(header::CACHE_CONTROL, "no-cache");
    }
    Some(bygger.body(Body::from_stream(svar.bytes_stream())).unwrap_or_else(|_| StatusCode::BAD_GATEWAY.into_response()))
}

/// En WebSocket: forespørselen sendes som den er, og etter svaret går
/// bytene uendret begge veier. Da forhandler nettleseren og code-server
/// selv om komprimering og protokoll.
async fn oppgrader(vert: &str, mut foresporsel: Request, maal: &str) -> anyhow::Result<Response> {
    let mut opp = TcpStream::connect(vert).await?;
    let mut hode = format!("{} {maal} HTTP/1.1\r\n", foresporsel.method()).into_bytes();
    for (navn, verdi) in foresporsel.headers() {
        hode.extend_from_slice(navn.as_str().as_bytes());
        hode.extend_from_slice(b": ");
        hode.extend_from_slice(verdi.as_bytes());
        hode.extend_from_slice(b"\r\n");
    }
    hode.extend_from_slice(b"\r\n");
    opp.write_all(&hode).await?;

    // Svaret: statuslinjen og overskriftene.
    let mut lest = Vec::new();
    let slutt = loop {
        if let Some(i) = lest.windows(4).position(|v| v == b"\r\n\r\n") {
            break i + 4;
        }
        let mut bit = [0u8; 2048];
        let n = opp.read(&mut bit).await?;
        if n == 0 || lest.len() > 64 * 1024 {
            anyhow::bail!("{vert} svarte ikke på oppgraderingen");
        }
        lest.extend_from_slice(&bit[..n]);
    };
    let rest = lest.split_off(slutt);
    let tekst = String::from_utf8_lossy(&lest);
    let mut linjer = tekst.split("\r\n");
    let status: u16 = linjer.next().and_then(|l| l.split_whitespace().nth(1)).and_then(|s| s.parse().ok()).unwrap_or(502);
    let mut overskrifter = HeaderMap::new();
    for linje in linjer {
        if let Some((navn, verdi)) = linje.split_once(':') {
            if let (Ok(n), Ok(v)) = (HeaderName::from_bytes(navn.trim().as_bytes()), HeaderValue::from_str(verdi.trim())) {
                overskrifter.append(n, v);
            }
        }
    }
    let mut svar = Response::new(Body::empty());
    *svar.status_mut() = StatusCode::from_u16(status)?;
    *svar.headers_mut() = overskrifter;
    if status != 101 {
        *svar.body_mut() = Body::from(rest);
        return Ok(svar);
    }
    let oppgradert = hyper::upgrade::on(&mut foresporsel);
    tokio::spawn(async move {
        if let Ok(klient) = oppgradert.await {
            let mut klient = TokioIo::new(klient);
            if !rest.is_empty() && klient.write_all(&rest).await.is_err() {
                return;
            }
            let _ = tokio::io::copy_bidirectional(&mut klient, &mut opp).await;
        }
    });
    Ok(svar)
}

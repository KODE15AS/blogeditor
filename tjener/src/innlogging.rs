//! Innlogging gjennom Kontakter (OIDC med kode og PKCE, offentlig klient).
//!
//! Gjelder kall som kommer fra rutr-gateway, altså `blogeditor.kode15.app`.
//! Kall gjennom Tailscale Serve slipper inn som før (`main.rs`, `adgang`).
//! Fasiten er `kontakter/docs/koble-til-kontakter.md`.
//!
//! - Nettleseren går til `oidc/authorize` og `oidc/logout` hos Kontakter.
//!   Kodebyttet, `oidc/userinfo` og nøklene hentes av tjeneren over
//!   Øst-Vest (`http://kontakter.rutr.kode15.app`, norm «rutr»).
//! - `blogeditor:redigere` er den ene rettigheten (Jørn 22.12.2026). Den
//!   slipper personen inn og gir alt, også å publisere. Kontakter spørres
//!   ferskt hver gang noe publiseres (`wp.rs`).
//! - Øktene ligger bare i minnet og varer like lenge som tilgangstokenet
//!   (1 time). Det finnes ingen refresh-tokens: en ny økt hentes med
//!   `prompt=none`, i en skjult ramme før den gamle går ut, og ved neste
//!   side etter en omstart. Personen merker det ikke så lenge økten i
//!   Kontakter lever.
//! - `sub` er den faste id-en til personen, `name` til visning. E-posten
//!   finner brukeren i WordPress: hver person er sin egen bruker der, med
//!   navnet i Kontakter (Jørn 21.12.2026). Den ligger bare i minnet.
//!   Telefonen leses ikke.
//! - Én skriver om gangen. Den neste ser hvem som skriver, og kan ta over.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Extension, Json,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::App;

const KAKE: &str = "__Host-blogeditor";
/// Informasjonskapselen lever lenger enn økten bak den. Det er ikke den
/// som slipper noen inn, bare navnet på økten.
const KAKE_ALDER: u64 = 7 * 24 * 3600;
const VENTETID: Duration = Duration::from_secs(600);
/// `/oidc/logg-inn` er åpen for alle. Taket hindrer at noen fyller minnet
/// med innlogginger som aldri fullføres.
const MAKS_VENTENDE: usize = 500;
const MAKS_OKTER: usize = 200;
/// Flaten spør etter tilstanden hvert 2,5 sekund. Har den som skriver,
/// ikke spurt på et minutt, er vinduet lukket, og en annen får skrive.
const HOLDES: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kilde {
    Kontakter,
    Tailscale,
}

/// Den som er logget inn, slik Kontakter beskrev hen sist vi spurte.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    /// `kontakter:<sub>` eller `tailscale:<bruker>`. Fast, også når navnet endres.
    pub id: String,
    pub navn: String,
    /// Finner brukeren i WordPress. Tom når Kontakter ikke har en e-post.
    pub epost: String,
    pub kan_bruke: bool,
    pub kan_publisere: bool,
    pub kilde: Kilde,
}

/// En annen skriver i Blogeditor nå. Satt av `adgang` for `/api/tilstand`.
#[derive(Clone, Debug, Default)]
pub struct Opptatt(pub Option<String>);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stille {
    /// Prøv `prompt=none` først. Svarer Kontakter at personen må logge
    /// inn, går vi videre til vanlig innlogging.
    Forst,
    /// Fornyelsen i den skjulte rammen: bare `prompt=none`.
    Bare,
    Nei,
}

struct Ventende {
    verifier: String,
    nonce: String,
    til: String,
    stille: Stille,
    laget: Instant,
}

struct Okt {
    tilgang: String,
    person: Person,
    utloper: Instant,
    sjekket: Instant,
}

struct Skriver {
    id: String,
    navn: String,
    sist: Instant,
}

pub struct Innlogging {
    /// `iss`, og adressen nettleseren går til.
    utsteder: String,
    /// Adressen tjeneren når Kontakter på over Øst-Vest.
    intern: String,
    klient: String,
    tilbake: String,
    hjem: String,
    bruk: String,
    publiser: String,
    http: reqwest::Client,
    sjekk: Mutex<Option<Duration>>,
    nokler: tokio::sync::RwLock<Vec<Value>>,
    ventende: Mutex<HashMap<String, Ventende>>,
    okter: Mutex<HashMap<String, Okt>>,
    skriver: Mutex<Option<Skriver>>,
}

fn tilfeldig() -> String {
    let mut b = [0u8; 32];
    rand::rng().fill_bytes(&mut b);
    URL_SAFE_NO_PAD.encode(b)
}

fn naa_unix() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn har(info: &Value, rettighet: &str, naa: chrono::DateTime<chrono::Utc>) -> bool {
    info["rettigheter"].as_array().is_some_and(|liste| {
        liste.iter().any(|r| {
            r["rettighet"].as_str() == Some(rettighet)
                && match &r["gyldig_til"] {
                    Value::Null => true,
                    Value::String(til) => chrono::DateTime::parse_from_rfc3339(til).is_ok_and(|t| t.with_timezone(&chrono::Utc) > naa),
                    _ => false,
                }
        })
    })
}

/// Leser personen ut av svaret fra `oidc/userinfo`. En rettighet gjelder
/// når den ikke har sluttid, eller sluttiden ligger fram i tid. Å
/// publisere krever også å kunne bruke Blogeditor.
pub fn person_fra_userinfo(info: &Value, bruk: &str, publiser: &str, naa: chrono::DateTime<chrono::Utc>) -> Option<Person> {
    let sub = match &info["sub"] {
        Value::String(s) if !s.is_empty() => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    let kan_bruke = har(info, bruk, naa);
    Some(Person {
        id: format!("kontakter:{sub}"),
        navn: info["name"].as_str().unwrap_or("").trim().to_string(),
        epost: info["email"].as_str().unwrap_or("").trim().to_lowercase(),
        kan_bruke,
        kan_publisere: kan_bruke && (publiser.is_empty() || har(info, publiser, naa)),
        kilde: Kilde::Kontakter,
    })
}

/// Bare stier i Blogeditor godtas som mål etter innlogging.
fn trygg_sti(til: Option<String>) -> String {
    til.filter(|t| t.starts_with('/') && !t.starts_with("//") && !t.contains('\\') && !t.starts_with("/oidc/logg-"))
        .unwrap_or_else(|| "/".into())
}

/// Sjekker signaturen (ES256) og kravene i ID-tokenet. Tokenet hentes
/// over Øst-Vest uten TLS, så signaturen kan ikke hoppes over.
pub fn sjekk_id_token(id_token: &str, nokler: &[Value], utsteder: &str, klient: &str, nonce: &str, naa: i64) -> Result<String, String> {
    use p256::ecdsa::{signature::Verifier, Signature, VerifyingKey};
    let deler: Vec<&str> = id_token.split('.').collect();
    let [hode, nyttelast, signatur] = deler.as_slice() else {
        return Err("ugyldig id_token".into());
    };
    let les = |del: &str| -> Result<Value, String> {
        let b = URL_SAFE_NO_PAD.decode(del).map_err(|e| e.to_string())?;
        serde_json::from_slice(&b).map_err(|e| e.to_string())
    };
    let hode = les(hode)?;
    if hode["alg"] != "ES256" {
        return Err(format!("id_token er signert med {}, ikke ES256", hode["alg"]));
    }
    let kid = hode["kid"].as_str();
    let nokkel = nokler
        .iter()
        .find(|n| n["kty"] == "EC" && n["crv"] == "P-256" && (kid.is_none() || n["kid"].as_str() == kid))
        .ok_or("fant ikke nøkkelen id_token er signert med")?;
    let koord = |n: &str| URL_SAFE_NO_PAD.decode(nokkel[n].as_str().unwrap_or("")).map_err(|e| e.to_string());
    let (x, y) = (koord("x")?, koord("y")?);
    if x.len() != 32 || y.len() != 32 {
        return Err("ugyldig nøkkel i jwks".into());
    }
    let mut punkt = vec![4u8];
    punkt.extend(x);
    punkt.extend(y);
    let vk = VerifyingKey::from_sec1_bytes(&punkt).map_err(|e| e.to_string())?;
    let sig = Signature::from_slice(&URL_SAFE_NO_PAD.decode(signatur).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let signert = &id_token[..id_token.len() - signatur.len() - 1];
    vk.verify(signert.as_bytes(), &sig).map_err(|_| "signaturen på id_token stemmer ikke".to_string())?;

    let krav = les(nyttelast)?;
    let aud_ok = match &krav["aud"] {
        Value::String(a) => a == klient,
        Value::Array(a) => a.iter().any(|x| x.as_str() == Some(klient)),
        _ => false,
    };
    if krav["iss"].as_str() != Some(utsteder) || !aud_ok || krav["nonce"].as_str() != Some(nonce) || krav["exp"].as_i64().unwrap_or(0) <= naa {
        return Err("kravene i id_token stemmer ikke".into());
    }
    match &krav["sub"] {
        Value::String(s) if !s.is_empty() => Ok(format!("kontakter:{s}")),
        Value::Number(n) => Ok(format!("kontakter:{n}")),
        _ => Err("id_token mangler sub".into()),
    }
}

fn miljo(navn: &str, standard: &str) -> String {
    std::env::var(navn).ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| standard.to_string())
}

impl Innlogging {
    pub fn fra_miljo() -> Arc<Innlogging> {
        let tilbake = miljo("OIDC_TILBAKE", "https://blogeditor.kode15.app/oidc/tilbake");
        let hjem = reqwest::Url::parse(&tilbake).map(|u| format!("{}/", u.origin().ascii_serialization())).expect("OIDC_TILBAKE er ikke en gyldig adresse");
        Arc::new(Innlogging {
            utsteder: miljo("OIDC_UTSTEDER", "https://kontakter.kode15.app"),
            intern: miljo("OIDC_INTERN", "http://kontakter.rutr.kode15.app"),
            klient: miljo("OIDC_KLIENT", "blogeditor"),
            tilbake,
            hjem,
            bruk: miljo("BLOGEDITOR_RETTIGHET", "blogeditor:redigere"),
            // Tom: rettigheten over er nok til å publisere. Det er regelen
            // (én rettighet per Drengr). En egen rettighet for publisering
            // settes bare her når Jørn har bestemt det.
            publiser: match std::env::var("BLOGEDITOR_RETTIGHET_PUBLISER") {
                Ok(v) if !v.trim().is_empty() && v.trim() != "-" => v.trim().to_string(),
                _ => String::new(),
            },
            http: reqwest::Client::builder().user_agent("blogeditor").timeout(Duration::from_secs(10)).build().unwrap(),
            sjekk: Mutex::new(None),
            nokler: tokio::sync::RwLock::new(Vec::new()),
            ventende: Mutex::new(HashMap::new()),
            okter: Mutex::new(HashMap::new()),
            skriver: Mutex::new(None),
        })
    }

    /// `kode15_sjekk_sekunder` fra Kontakter. Oppsettet ligger bare på den
    /// offentlige adressen, ikke på ruten over Øst-Vest. Svarer den ikke,
    /// gjelder 300 sekunder, som er det Kontakter oppgir i dag.
    async fn sjekk_hvert(&self) -> Duration {
        if let Some(d) = *self.sjekk.lock().unwrap() {
            return d;
        }
        let url = format!("{}/.well-known/openid-configuration", self.utsteder);
        let d = match self.http.get(url).send().await {
            Ok(s) if s.status().is_success() => s.json::<Value>().await.ok().filter(|d| d["issuer"].as_str() == Some(self.utsteder.as_str())),
            _ => None,
        };
        let sek = d.as_ref().and_then(|d| d["kode15_sjekk_sekunder"].as_u64());
        let varighet = Duration::from_secs(sek.unwrap_or(300).clamp(10, 3600));
        if sek.is_some() {
            *self.sjekk.lock().unwrap() = Some(varighet);
        }
        varighet
    }

    async fn nokler(&self, ny: bool) -> Result<Vec<Value>, String> {
        if !ny {
            let n = self.nokler.read().await;
            if !n.is_empty() {
                return Ok(n.clone());
            }
        }
        let svar = self.http.get(format!("{}/oidc/jwks", self.intern)).send().await.map_err(|e| format!("jwks: {e}"))?;
        if !svar.status().is_success() {
            return Err(format!("jwks: HTTP {}", svar.status()));
        }
        let d: Value = svar.json().await.map_err(|e| format!("jwks: {e}"))?;
        let liste = d["keys"].as_array().cloned().unwrap_or_default();
        *self.nokler.write().await = liste.clone();
        Ok(liste)
    }

    /// Spør Kontakter hvem tokenet tilhører. `None` når tokenet ikke
    /// lenger gjelder (utlogget, sperret eller utløpt).
    async fn spor_kontakter(&self, tilgang: &str) -> Result<Option<Person>, String> {
        let svar = self.http.get(format!("{}/oidc/userinfo", self.intern)).bearer_auth(tilgang).send().await.map_err(|e| e.to_string())?;
        if svar.status() == StatusCode::UNAUTHORIZED {
            return Ok(None);
        }
        if !svar.status().is_success() {
            return Err(format!("userinfo: HTTP {}", svar.status()));
        }
        let info: Value = svar.json().await.map_err(|e| e.to_string())?;
        Ok(person_fra_userinfo(&info, &self.bruk, &self.publiser, chrono::Utc::now()))
    }

    fn okt_fra(h: &HeaderMap) -> Option<String> {
        h.get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|del| del.trim().split_once('='))
            .find(|(navn, _)| *navn == KAKE)
            .map(|(_, verdi)| verdi.to_string())
            .filter(|v| !v.is_empty())
    }

    /// Personen bak økten, og hvor mange sekunder økten har igjen. Med
    /// `fersk` spørres Kontakter alltid (før noe publiseres). Ellers
    /// gjenbrukes svaret i `kode15_sjekk_sekunder`. Svarer ikke Kontakter
    /// når det må spørres, avsluttes økten.
    pub async fn person(&self, h: &HeaderMap, fersk: bool) -> Option<(Person, u64)> {
        let id = Self::okt_fra(h)?;
        let (tilgang, person, sjekket, utloper) = {
            let mut okter = self.okter.lock().unwrap();
            let naa = Instant::now();
            okter.retain(|_, o| o.utloper > naa);
            let o = okter.get(&id)?;
            (o.tilgang.clone(), o.person.clone(), o.sjekket, o.utloper)
        };
        let igjen = utloper.saturating_duration_since(Instant::now()).as_secs();
        if !fersk && sjekket.elapsed() < self.sjekk_hvert().await {
            return Some((person, igjen));
        }
        let svar = self.spor_kontakter(&tilgang).await;
        let mut okter = self.okter.lock().unwrap();
        match svar {
            Ok(Some(p)) if p.id == person.id => {
                if let Some(okt) = okter.get_mut(&id) {
                    okt.person = p.clone();
                    okt.sjekket = Instant::now();
                }
                Some((p, igjen))
            }
            other => {
                if let Err(feil) = other {
                    eprintln!("Innlogging: Kontakter svarte ikke da {} ble sjekket: {feil}", person.navn);
                }
                okter.remove(&id);
                None
            }
        }
    }

    /// Holder Blogeditor for personen. `Some(navn)` når en annen skriver nå.
    pub fn hold(&self, p: &Person) -> Option<String> {
        let mut s = self.skriver.lock().unwrap();
        match &mut *s {
            Some(sk) if sk.id != p.id && sk.sist.elapsed() < HOLDES => Some(sk.navn.clone()),
            Some(sk) if sk.id == p.id => {
                sk.sist = Instant::now();
                sk.navn = p.navn.clone();
                None
            }
            _ => {
                *s = Some(Skriver { id: p.id.clone(), navn: p.navn.clone(), sist: Instant::now() });
                None
            }
        }
    }

    pub fn ta_over(&self, p: &Person) {
        *self.skriver.lock().unwrap() = Some(Skriver { id: p.id.clone(), navn: p.navn.clone(), sist: Instant::now() });
    }

    fn slipp(&self, id: &str) {
        let mut s = self.skriver.lock().unwrap();
        if s.as_ref().is_some_and(|sk| sk.id == id) {
            *s = None;
        }
    }

    fn start(&self, til: String, stille: Stille) -> Response {
        let (state, nonce, verifier) = (tilfeldig(), tilfeldig(), tilfeldig());
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        {
            let mut v = self.ventende.lock().unwrap();
            v.retain(|_, x| x.laget.elapsed() < VENTETID);
            if v.len() >= MAKS_VENTENDE {
                return side(StatusCode::SERVICE_UNAVAILABLE, "For mange innlogginger pågår akkurat nå. Prøv igjen om noen minutter.", None);
            }
            v.insert(state.clone(), Ventende { verifier, nonce: nonce.clone(), til, stille, laget: Instant::now() });
        }
        let mut param = vec![
            ("response_type", "code"),
            ("client_id", self.klient.as_str()),
            ("redirect_uri", self.tilbake.as_str()),
            ("scope", "openid profile email"),
            ("state", state.as_str()),
            ("nonce", nonce.as_str()),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
        ];
        if stille != Stille::Nei {
            param.push(("prompt", "none"));
        }
        let url = reqwest::Url::parse_with_params(&format!("{}/oidc/authorize", self.utsteder), &param).unwrap();
        Redirect::to(url.as_str()).into_response()
    }

    async fn fullfor(&self, kode: &str, v: &Ventende) -> Result<(String, Person), String> {
        let svar = self
            .http
            .post(format!("{}/oidc/token", self.intern))
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", kode),
                ("redirect_uri", self.tilbake.as_str()),
                ("client_id", self.klient.as_str()),
                ("code_verifier", v.verifier.as_str()),
            ])
            .send()
            .await
            .map_err(|e| format!("token: {e}"))?;
        let status = svar.status();
        let token: Value = svar.json().await.map_err(|e| format!("token: HTTP {status}: {e}"))?;
        if !status.is_success() {
            return Err(format!("token: HTTP {status}: {}", token["error"]));
        }
        let tilgang = token["access_token"].as_str().ok_or("token: mangler access_token")?;
        let varighet = token["expires_in"].as_u64().unwrap_or(3600).clamp(60, 3600);
        let id_token = token["id_token"].as_str().ok_or("token: mangler id_token")?;
        let sjekk = |n: &[Value]| sjekk_id_token(id_token, n, &self.utsteder, &self.klient, &v.nonce, naa_unix());
        // En ny nøkkel hos Kontakter: hent nøklene på nytt én gang.
        let sub = match sjekk(&self.nokler(false).await?) {
            Ok(s) => s,
            Err(_) => sjekk(&self.nokler(true).await?)?,
        };
        let person = self.spor_kontakter(tilgang).await?.ok_or("userinfo avviste tokenet")?;
        if person.id != sub {
            return Err("sub stemmer ikke mellom id_token og userinfo".into());
        }
        let okt = tilfeldig();
        let mut okter = self.okter.lock().unwrap();
        let naa = Instant::now();
        okter.retain(|_, o| o.utloper > naa);
        if okter.len() >= MAKS_OKTER {
            return Err("for mange økter".into());
        }
        okter.insert(okt.clone(), Okt { tilgang: tilgang.to_string(), person: person.clone(), utloper: naa + Duration::from_secs(varighet), sjekket: naa });
        Ok((okt, person))
    }
}

fn kake(verdi: &str, alder: u64) -> String {
    format!("{KAKE}={verdi}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age={alder}")
}

fn tekst_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// En kort side i KODE15-profilen, for det som skjer før flaten er lastet.
fn side(status: StatusCode, tekst: &str, knapp: Option<(&str, &str)>) -> Response {
    let knapp = knapp.map(|(href, navn)| format!("<p><a class=\"knapp\" href=\"{href}\">{navn}</a></p>")).unwrap_or_default();
    let html = format!(
        "<!doctype html><html lang=\"nb\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>Blogeditor</title><style>\
         body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#f6f5f2;color:#1d1d1b;font:16px/1.5 system-ui,sans-serif}}\
         main{{max-width:28rem;padding:2rem}}h1{{font:700 1.4rem Montserrat,system-ui,sans-serif;margin:0 0 1rem}}\
         .knapp{{display:inline-block;padding:.6rem 1.4rem;border-radius:999px;background:#1d1d1b;color:#fff;text-decoration:none;font-weight:600}}\
         </style><main><h1>Blogeditor</h1><p>{}</p>{knapp}</main></html>",
        tekst_html(tekst)
    );
    (status, [(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], html).into_response()
}

fn er_side(h: &HeaderMap) -> bool {
    match h.get("sec-fetch-mode").and_then(|v| v.to_str().ok()) {
        Some(m) => m == "navigate",
        None => h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("text/html")),
    }
}

fn i_ramme(h: &HeaderMap) -> bool {
    h.get("sec-fetch-dest").and_then(|v| v.to_str().ok()).is_some_and(|d| d == "iframe" || d == "frame")
}

/// Ramme som laster vinduet rundt seg på nytt. Selve vinduet går da
/// gjennom innloggingen, noe en ramme ikke kan.
fn last_vinduet_paa_nytt(status: StatusCode) -> Response {
    let html = "<!doctype html><meta charset=\"utf-8\"><script>try{top.location.reload()}catch(e){}</script>";
    (status, [(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], html).into_response()
}

/// Svaret til den som ikke har en økt. En side sendes gjennom
/// innloggingen. `fetch` og WebSocket kan ikke følge den, og får 401:
/// flaten laster da siden på nytt.
pub fn uten_okt(app: &App, h: &HeaderMap, sti_og_sporring: &str) -> Response {
    if i_ramme(h) {
        return last_vinduet_paa_nytt(StatusCode::UNAUTHORIZED);
    }
    if er_side(h) {
        return app.inn.start(trygg_sti(Some(sti_og_sporring.to_string())), Stille::Forst);
    }
    (StatusCode::UNAUTHORIZED, [(header::CACHE_CONTROL, "no-store")], Json(json!({ "feil": "Du er ikke logget inn. Last siden på nytt.", "logg_inn": true }))).into_response()
}

/// Logget inn i Kontakter, men uten rollen «Blogeditor».
pub fn uten_tilgang(h: &HeaderMap, p: &Person) -> Response {
    if i_ramme(h) {
        return last_vinduet_paa_nytt(StatusCode::FORBIDDEN);
    }
    if er_side(h) {
        let hvem = if p.navn.is_empty() { "Du".to_string() } else { p.navn.clone() };
        return side(
            StatusCode::FORBIDDEN,
            &format!("{hvem} er logget inn i Kontakter, men har ikke tilgang til Blogeditor. Be Jørn om rollen «Blogeditor»."),
            Some(("/oidc/logg-ut", "Logg ut")),
        );
    }
    (StatusCode::FORBIDDEN, Json(json!({ "feil": "Du har ikke tilgang til Blogeditor." }))).into_response()
}

/// En annen skriver nå. Flaten viser det med «Ta over» (`/api/tilstand`).
pub fn opptatt(h: &HeaderMap, navn: &str) -> Response {
    let tekst = format!("{navn} skriver i Blogeditor nå.");
    if er_side(h) || i_ramme(h) {
        return side(StatusCode::LOCKED, &tekst, None);
    }
    (StatusCode::LOCKED, Json(json!({ "feil": tekst, "skriver": navn }))).into_response()
}

#[derive(Deserialize)]
pub struct LoggInn {
    til: Option<String>,
    stille: Option<String>,
}

/// `GET /oidc/logg-inn?til=/sti`: sender nettleseren til Kontakter. Med
/// `stille=1` bare uten å vise noe (fornyelsen i den skjulte rammen).
pub async fn logg_inn(State(app): State<Arc<App>>, Query(q): Query<LoggInn>) -> Response {
    if q.stille.as_deref() == Some("1") {
        return app.inn.start("/oidc/fornyet".into(), Stille::Bare);
    }
    app.inn.start(trygg_sti(q.til), Stille::Forst)
}

#[derive(Deserialize)]
pub struct Tilbake {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    iss: Option<String>,
}

/// `GET /oidc/tilbake`: Kontakter sender nettleseren hit med koden.
pub async fn tilbake(State(app): State<Arc<App>>, Query(q): Query<Tilbake>) -> Response {
    let inn = &app.inn;
    let igjen = Some(("/oidc/logg-inn", "Logg inn"));
    let Some(v) = q.state.as_ref().and_then(|s| inn.ventende.lock().unwrap().remove(s)) else {
        return side(StatusCode::BAD_REQUEST, "Innloggingen er utløpt.", igjen);
    };
    if v.laget.elapsed() > VENTETID {
        return side(StatusCode::BAD_REQUEST, "Innloggingen er utløpt.", igjen);
    }
    if q.iss.as_ref().is_some_and(|i| *i != inn.utsteder) {
        return side(StatusCode::BAD_REQUEST, "Svaret kom ikke fra Kontakter.", igjen);
    }
    if let Some(feil) = q.error {
        let ma_logge_inn = matches!(feil.as_str(), "login_required" | "interaction_required" | "consent_required" | "account_selection_required");
        return match (v.stille, ma_logge_inn) {
            (Stille::Forst, true) => inn.start(v.til, Stille::Nei),
            (Stille::Bare, _) => Redirect::to("/oidc/fornyet?ok=0").into_response(),
            _ => {
                eprintln!("Innlogging: Kontakter svarte {feil}");
                side(StatusCode::FORBIDDEN, "Innloggingen ble avbrutt.", igjen)
            }
        };
    }
    let Some(kode) = q.code else {
        return side(StatusCode::BAD_REQUEST, "Kontakter sendte ingen kode.", igjen);
    };
    match inn.fullfor(&kode, &v).await {
        Ok((okt, person)) => {
            if v.stille != Stille::Bare {
                eprintln!("Innlogging: {} ({}) er logget inn{}.", person.navn, person.id, if person.kan_bruke { "" } else { ", uten tilgang til Blogeditor" });
            }
            ([(header::SET_COOKIE, kake(&okt, KAKE_ALDER))], Redirect::to(&v.til)).into_response()
        }
        Err(feil) => {
            eprintln!("Innlogging: {feil}");
            if v.stille == Stille::Bare {
                return Redirect::to("/oidc/fornyet?ok=0").into_response();
            }
            side(StatusCode::BAD_GATEWAY, "Innloggingen kunne ikke fullføres. Prøv igjen.", igjen)
        }
    }
}

/// Slutten på fornyelsen i den skjulte rammen: sier fra til flaten.
pub async fn fornyet(Query(q): Query<HashMap<String, String>>) -> Response {
    let ok = q.get("ok").map(|v| v != "0").unwrap_or(true);
    let html = format!("<!doctype html><meta charset=\"utf-8\"><script>parent.postMessage({{blogeditorFornyet:{ok}}},location.origin)</script>");
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], html).into_response()
}

/// `GET /oidc/logg-ut`: avslutter økten her og logger ut av Kontakter,
/// som sender personen tilbake til forsiden av Blogeditor.
pub async fn logg_ut(State(app): State<Arc<App>>, h: HeaderMap) -> Response {
    let inn = &app.inn;
    if let Some(id) = Innlogging::okt_fra(&h) {
        if let Some(okt) = inn.okter.lock().unwrap().remove(&id) {
            inn.slipp(&okt.person.id);
            eprintln!("Innlogging: {} ({}) logget ut.", okt.person.navn, okt.person.id);
        }
    }
    let url = reqwest::Url::parse_with_params(&format!("{}/oidc/logout", inn.utsteder), &[("client_id", inn.klient.as_str()), ("post_logout_redirect_uri", inn.hjem.as_str())]).unwrap();
    ([(header::SET_COOKIE, kake("", 0))], Redirect::to(url.as_str())).into_response()
}

/// `POST /api/ta-over`: den som spør, skriver fra nå. Den andre ser det
/// ved neste avlesning av tilstanden.
pub async fn ta_over(State(app): State<Arc<App>>, Extension(p): Extension<Person>) -> Response {
    app.inn.ta_over(&p);
    eprintln!("{} ({}) tok over Blogeditor.", p.navn, p.id);
    Json(json!({ "ok": true })).into_response()
}

/// Kan personen publisere nå? Kontakter spørres ferskt hver gang.
pub async fn kan_publisere(app: &App, h: &HeaderMap, p: &Person) -> bool {
    match p.kilde {
        Kilde::Tailscale => p.kan_publisere,
        Kilde::Kontakter => app.inn.person(h, true).await.is_some_and(|(p, _)| p.kan_publisere),
    }
}

/// Hvor lenge økten har igjen, for fornyelsen i flaten.
pub async fn igjen(app: &App, h: &HeaderMap) -> Option<u64> {
    let id = Innlogging::okt_fra(h)?;
    let okter = app.inn.okter.lock().unwrap();
    okter.get(&id).map(|o| o.utloper.saturating_duration_since(Instant::now()).as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naa() -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339("2026-12-21T09:00:00Z").unwrap().with_timezone(&chrono::Utc)
    }

    fn info(rettigheter: &[(&str, Option<&str>)]) -> Value {
        json!({ "sub": "12", "name": "Janne", "email": "j@x.no", "phone_number": "+47",
            "rettigheter": rettigheter.iter().map(|(r, t)| json!({ "rettighet": r, "gyldig_til": t })).collect::<Vec<_>>() })
    }

    // Rettigheten i Kontakter, og en oppdiktet rettighet til for å prøve at
    // en egen rettighet for publisering kan kreves.
    const R: &str = "blogeditor:redigere";
    const EKSTRA: &str = "prove:ekstra";

    #[test]
    fn begge_rettighetene() {
        let p = person_fra_userinfo(&info(&[(R, None), (EKSTRA, None)]), R, EKSTRA, naa()).unwrap();
        assert_eq!(p.id, "kontakter:12");
        assert_eq!(p.navn, "Janne");
        assert_eq!(p.epost, "j@x.no");
        assert!(p.kan_bruke && p.kan_publisere);
    }

    #[test]
    fn uten_den_ekstra_kan_ingen_publisere_nar_den_kreves() {
        let p = person_fra_userinfo(&info(&[(R, None)]), R, EKSTRA, naa()).unwrap();
        assert!(p.kan_bruke && !p.kan_publisere);
    }

    #[test]
    fn den_ekstra_alene_gir_ingen_adgang() {
        let p = person_fra_userinfo(&info(&[(EKSTRA, None)]), R, EKSTRA, naa()).unwrap();
        assert!(!p.kan_bruke && !p.kan_publisere);
    }

    #[test]
    fn en_rettighet_gir_alt() {
        let p = person_fra_userinfo(&info(&[(R, None)]), R, "", naa()).unwrap();
        assert!(p.kan_bruke && p.kan_publisere);
    }

    #[test]
    fn sluttid_handheves() {
        let med = |til: &str| person_fra_userinfo(&info(&[(R, Some(til))]), R, "", naa()).unwrap().kan_bruke;
        assert!(med("2026-12-21T10:00:00Z"));
        assert!(!med("2026-12-21T08:59:59Z"));
        assert!(!med("i morgen"));
    }

    #[test]
    fn svar_uten_person_avvises() {
        assert!(person_fra_userinfo(&json!({ "rettigheter": [] }), "a", "b", naa()).is_none());
        assert!(person_fra_userinfo(&json!({ "sub": "" }), "a", "b", naa()).is_none());
    }

    #[test]
    fn bare_egne_stier_etter_innlogging() {
        assert_eq!(trygg_sti(Some("/?innlegg=4".into())), "/?innlegg=4");
        assert_eq!(trygg_sti(Some("//ond.example".into())), "/");
        assert_eq!(trygg_sti(Some("https://ond.example".into())), "/");
        assert_eq!(trygg_sti(Some("/\\ond.example".into())), "/");
        assert_eq!(trygg_sti(Some("/oidc/logg-ut".into())), "/");
        assert_eq!(trygg_sti(None), "/");
    }

    #[test]
    fn signaturen_paa_id_token() {
        use p256::ecdsa::{signature::Signer, Signature, SigningKey};
        let sk = SigningKey::from_slice(&[7u8; 32]).unwrap();
        let punkt = sk.verifying_key().to_encoded_point(false);
        let jwk = json!({ "kty": "EC", "crv": "P-256", "kid": "k1",
            "x": URL_SAFE_NO_PAD.encode(punkt.x().unwrap()), "y": URL_SAFE_NO_PAD.encode(punkt.y().unwrap()) });
        let lag = |krav: Value| {
            let inn = format!("{}.{}", URL_SAFE_NO_PAD.encode(json!({ "alg": "ES256", "kid": "k1" }).to_string()), URL_SAFE_NO_PAD.encode(krav.to_string()));
            let sig: Signature = sk.sign(inn.as_bytes());
            format!("{inn}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes()))
        };
        let krav = json!({ "iss": "https://k", "aud": "blogeditor", "nonce": "n", "exp": 2000, "sub": "12" });
        let t = lag(krav.clone());
        assert_eq!(sjekk_id_token(&t, &[jwk.clone()], "https://k", "blogeditor", "n", 1000).unwrap(), "kontakter:12");
        assert!(sjekk_id_token(&t, &[jwk.clone()], "https://k", "blogeditor", "annen", 1000).is_err());
        assert!(sjekk_id_token(&t, &[jwk.clone()], "https://k", "blogeditor", "n", 3000).is_err());
        assert!(sjekk_id_token(&t, &[jwk.clone()], "https://k", "annen-klient", "n", 1000).is_err());
        // Endret nyttelast med den gamle signaturen.
        let mut deler: Vec<String> = t.split('.').map(String::from).collect();
        deler[1] = URL_SAFE_NO_PAD.encode(json!({ "iss": "https://k", "aud": "blogeditor", "nonce": "n", "exp": 2000, "sub": "1" }).to_string());
        assert!(sjekk_id_token(&deler.join("."), &[jwk], "https://k", "blogeditor", "n", 1000).is_err());
    }

    #[test]
    fn en_skriver_om_gangen() {
        std::env::remove_var("BLOGEDITOR_RETTIGHET_PUBLISER");
        let inn = Innlogging::fra_miljo();
        let p = |id: &str, navn: &str| Person { id: id.into(), navn: navn.into(), epost: String::new(), kan_bruke: true, kan_publisere: true, kilde: Kilde::Kontakter };
        let (jorn, janne) = (p("kontakter:1", "Jørn"), p("kontakter:2", "Janne"));
        assert_eq!(inn.hold(&jorn), None);
        assert_eq!(inn.hold(&janne).as_deref(), Some("Jørn"));
        inn.ta_over(&janne);
        assert_eq!(inn.hold(&jorn).as_deref(), Some("Janne"));
        inn.slipp("kontakter:2");
        assert_eq!(inn.hold(&jorn), None);
    }
}

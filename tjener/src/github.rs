//! GitHub-appen `kode15-raven-git`, og Prosjektgruppene den når.
//!
//! En Prosjektgruppe er en konto appen er installert på: brukerkontoen
//! KODE15AS, eller en av orgene. Appen har én installasjon per konto.
//!
//! To slags token:
//! - **Gruppetokenet** har alt appen har på kontoen. Bare tjeneren
//!   bruker det: til å liste, opprette og slette repoer.
//! - **Repo-tokenet** gjelder ett repo og bare innholdet. Det er dette
//!   git i containeren får, og dermed agenten. Prøvd 4.12.2026: et slikt
//!   token får 403 på å opprette repo.
//!
//! Skillet er ryddighet og ikke et vern: agenten har `docker.sock`.

use std::{
    collections::HashMap,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{anyhow, bail, Result};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::Mutex;

const API: &str = "https://api.github.com";
/// Et token varer en time. Det hentes på nytt etter 50 minutter.
const LEVETID: Duration = Duration::from_secs(50 * 60);
/// Så lenge huskes lista over gruppene.
const GRUPPER_HUSKES: Duration = Duration::from_secs(5 * 60);

#[derive(Clone, Serialize, Deserialize)]
pub struct Repo {
    pub navn: String,
    pub beskrivelse: String,
    pub endret: String,
}

#[derive(Clone, Serialize)]
pub struct Gruppe {
    pub navn: String,
    /// En brukerkonto, ikke en org. Repoer opprettes da på en annen måte.
    pub bruker: bool,
    #[serde(skip)]
    installasjon: u64,
}

pub struct GitHub {
    app_id: String,
    nokkel: EncodingKey,
    http: reqwest::Client,
    grupper: Mutex<Option<(Instant, Vec<Gruppe>)>>,
    /// Nøkkelen er `gruppe/repo` med små bokstaver. Gruppetokenet
    /// ligger under `gruppe/`.
    tokener: Mutex<HashMap<String, (Instant, String)>>,
}

impl GitHub {
    pub fn ny(app_id: String, pem: &str, http: reqwest::Client) -> Result<Self> {
        if app_id.is_empty() {
            bail!("GITHUB_APP_ID mangler");
        }
        Ok(Self {
            app_id,
            nokkel: EncodingKey::from_rsa_pem(pem.as_bytes()).map_err(|e| anyhow!("nøkkelen til GitHub-appen kan ikke leses: {e}"))?,
            http,
            grupper: Mutex::new(None),
            tokener: Mutex::new(HashMap::new()),
        })
    }

    fn jwt(&self) -> Result<String> {
        let naa = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let krav = json!({ "iat": naa - 60, "exp": naa + 540, "iss": self.app_id });
        Ok(jsonwebtoken::encode(&Header::new(Algorithm::RS256), &krav, &self.nokkel)?)
    }

    async fn svar(&self, foresporsel: reqwest::RequestBuilder, hva: &str) -> Result<Value> {
        let svar = foresporsel
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()
            .await
            .map_err(|e| anyhow!("{hva}: fikk ikke kontakt med GitHub ({e})"))?;
        let status = svar.status();
        let tekst = svar.text().await.unwrap_or_default();
        if !status.is_success() {
            let melding = serde_json::from_str::<Value>(&tekst)
                .ok()
                .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(str::to_string))
                .unwrap_or(tekst);
            bail!("{hva}: GitHub svarte {} ({melding})", status.as_u16());
        }
        Ok(if tekst.is_empty() { Value::Null } else { serde_json::from_str(&tekst)? })
    }

    /// Prosjektgruppene: kontoene appen er installert på, etter navn.
    pub async fn grupper(&self) -> Result<Vec<Gruppe>> {
        self.les_grupper(false).await
    }

    async fn les_grupper(&self, paa_nytt: bool) -> Result<Vec<Gruppe>> {
        let mut husket = self.grupper.lock().await;
        if let Some((tid, liste)) = husket.as_ref() {
            if !paa_nytt && tid.elapsed() < GRUPPER_HUSKES {
                return Ok(liste.clone());
            }
        }
        let v = self.svar(self.http.get(format!("{API}/app/installations?per_page=100")).bearer_auth(self.jwt()?), "Liste Prosjektgruppene").await?;
        let mut liste: Vec<Gruppe> = v
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|i| {
                        Some(Gruppe {
                            navn: i.pointer("/account/login")?.as_str()?.to_string(),
                            bruker: i.pointer("/account/type").and_then(Value::as_str) == Some("User"),
                            installasjon: i.get("id")?.as_u64()?,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        liste.sort_by_key(|g| g.navn.to_lowercase());
        *husket = Some((Instant::now(), liste.clone()));
        Ok(liste)
    }

    /// Gruppen med dette navnet. Store og små bokstaver er likt hos
    /// GitHub. Finnes den ikke, leses lista på nytt én gang: appen kan
    /// nettopp være installert.
    pub async fn gruppe(&self, navn: &str) -> Result<Gruppe> {
        let finn = |liste: Vec<Gruppe>| liste.into_iter().find(|g| g.navn.eq_ignore_ascii_case(navn));
        if let Some(g) = finn(self.les_grupper(false).await?) {
            return Ok(g);
        }
        finn(self.les_grupper(true).await?).ok_or_else(|| anyhow!("GitHub-appen er ikke installert hos {navn}"))
    }

    async fn token(&self, gruppe: &Gruppe, repo: Option<&str>) -> Result<String> {
        let nokkel = format!("{}/{}", gruppe.navn, repo.unwrap_or_default()).to_lowercase();
        if let Some((tid, token)) = self.tokener.lock().await.get(&nokkel) {
            if tid.elapsed() < LEVETID {
                return Ok(token.clone());
            }
        }
        let kropp = match repo {
            Some(r) => json!({ "repositories": [r], "permissions": { "contents": "write", "metadata": "read" } }),
            None => json!({}),
        };
        let v = self
            .svar(
                self.http.post(format!("{API}/app/installations/{}/access_tokens", gruppe.installasjon)).bearer_auth(self.jwt()?).json(&kropp),
                "Hente token",
            )
            .await?;
        let token = v.get("token").and_then(Value::as_str).ok_or_else(|| anyhow!("GitHub ga ikke noe token"))?.to_string();
        self.tokener.lock().await.insert(nokkel, (Instant::now(), token.clone()));
        Ok(token)
    }

    /// Tokenet git får for ett repo: bare innholdet, bare det repoet.
    pub async fn repo_token(&self, gruppe: &str, repo: &str) -> Result<String> {
        let g = self.gruppe(gruppe).await?;
        self.token(&g, Some(repo)).await
    }

    /// Repoene i gruppen, nyeste først. Arkiverte repoer er ikke med.
    pub async fn repoer(&self, gruppe: &str) -> Result<Vec<Repo>> {
        let g = self.gruppe(gruppe).await?;
        let token = self.token(&g, None).await?;
        let mut ut = Vec::new();
        for side in 1..=10 {
            let v = self
                .svar(
                    self.http.get(format!("{API}/installation/repositories?per_page=100&page={side}")).bearer_auth(&token),
                    "Liste Prosjektene",
                )
                .await?;
            let liste = v.get("repositories").and_then(Value::as_array).cloned().unwrap_or_default();
            let antall = liste.len();
            for r in liste {
                let eier = r.pointer("/owner/login").and_then(Value::as_str).unwrap_or_default();
                if !eier.eq_ignore_ascii_case(&g.navn) || r.get("archived").and_then(Value::as_bool).unwrap_or(false) {
                    continue;
                }
                ut.push(Repo {
                    navn: r.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
                    beskrivelse: r.get("description").and_then(Value::as_str).unwrap_or_default().to_string(),
                    endret: r.get("pushed_at").and_then(Value::as_str).unwrap_or_default().to_string(),
                });
            }
            if antall < 100 {
                break;
            }
        }
        ut.sort_by(|a, b| b.endret.cmp(&a.endret));
        Ok(ut)
    }

    /// Et tomt, privat repo i gruppen. Prøvd 5.12.2026: appen får
    /// opprette repoer også på brukerkontoen, med `/user/repos`.
    pub async fn opprett(&self, gruppe: &str, navn: &str, beskrivelse: &str) -> Result<()> {
        let g = self.gruppe(gruppe).await?;
        let token = self.token(&g, None).await?;
        let adresse = if g.bruker { format!("{API}/user/repos") } else { format!("{API}/orgs/{}/repos", g.navn) };
        self.svar(
            self.http.post(adresse).bearer_auth(&token).json(&json!({ "name": navn, "description": beskrivelse, "private": true, "auto_init": false })),
            "Opprette repoet",
        )
        .await?;
        Ok(())
    }

    pub async fn slett(&self, gruppe: &str, navn: &str) -> Result<()> {
        let g = self.gruppe(gruppe).await?;
        let token = self.token(&g, None).await?;
        self.svar(self.http.delete(format!("{API}/repos/{}/{navn}", g.navn)).bearer_auth(&token), "Slette repoet").await?;
        self.tokener.lock().await.remove(&format!("{}/{navn}", g.navn).to_lowercase());
        Ok(())
    }
}

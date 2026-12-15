//! API-et stripen bruker.

use std::{sync::Arc, time::Duration};

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Form, Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    github::{Gruppe, Repo},
    hugr, innboks, innstillinger, prosjekt, samtaler, sigma, App, Container,
};

/// En feil stripen viser til Jørn.
pub struct Feil(StatusCode, String);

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

type Svar<T> = Result<Json<T>, Feil>;

/// Kjører arbeidet ferdig også når nettleseren slipper forbindelsen.
/// Uten dette avbrytes arbeidet der det står: et Prosjekt kunne bli
/// laget hos GitHub uten å bli åpnet. Forbindelsen faller blant annet
/// når Docker endrer nettene på maskinen nettleseren står på.
async fn ferdig<T: Send + 'static>(arbeid: impl std::future::Future<Output = anyhow::Result<T>> + Send + 'static) -> Result<T, Feil> {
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

/// Går det en samtale i Prosjektet akkurat nå?
pub fn opptatt(app: &App, repo: Option<&str>) -> bool {
    let Ok(poster) = std::fs::read_dir(hugr::lager(app, repo).join("tasks")) else { return false };
    let mapper: Vec<std::path::PathBuf> = poster.flatten().map(|p| p.path()).collect();
    samtaler::gaar(mapper.iter().map(|m| m.as_path()))
}

#[derive(Serialize)]
pub struct TilstandUt {
    /// Mappen i `~/dev` til Prosjektet som er åpent.
    aapent: Option<String>,
    /// Prosjektgruppen og repoet hos GitHub.
    gruppe: Option<String>,
    repo: Option<String>,
    /// Prosjektgruppen velgeren åpner på.
    sist_gruppe: String,
    /// Adressen til editoren, med Prosjektets mappe.
    ide: String,
    agent: String,
    /// «dirigent» eller «velg»: om agenten kan velges i linjen over samtalen.
    samtale: String,
    agenter: Vec<hugr::AgentIListe>,
    container: Container,
    /// Prosjektet er Ravnkodr selv, og kan ikke bygges eller stoppes herfra.
    selv: bool,
    /// Containeren kjørte da Prosjektet ble åpnet. Ravnkodr stopper den ikke.
    i_drift: bool,
    /// Containeren er startet herfra, og stoppes når Prosjektet forlates.
    stoppes_ved_bytte: bool,
    /// En agent venter på ja til å bygge og sette Prosjektet i drift.
    bygg_venter: bool,
    /// Websiden til Prosjektet, når containeren er startet herfra og svarer.
    web: Option<WebUt>,
    /// Lenkene i README, vist når Prosjektet er i drift.
    lenker: Vec<prosjekt::Lenke>,
    /// Commitene hos GitHub som arbeidskopien mangler.
    bak: Option<u32>,
    varsel: String,
    opptatt: bool,
    /// Samtalen som står i ruten. `None` når ruten viser en tom samtale.
    denne: Option<samtaler::SamtaleUt>,
}

#[derive(Serialize)]
pub struct WebUt {
    /// Adressen stripen viser i ruten til høyre for samtalen.
    adresse: &'static str,
    /// Adressen «Egen fane» åpner: websidens egen port når den er satt
    /// opp (`RAVNKODR_WEB_ADRESSE`), ellers den samme som `adresse`.
    egen: String,
    /// Endrer seg når containeren er startet på nytt.
    start: String,
}

async fn les_tilstand(app: &App) -> anyhow::Result<TilstandUt> {
    let f = innstillinger::les_fasit(app)?;
    let i = innstillinger::les(app, &f);
    let t = app.t.lock().await;
    let aapent = t.aapent.clone();
    let kjorer = t.container.tilstand == "kjorer";
    Ok(TilstandUt {
        gruppe: t.hvem.as_ref().map(|h| h.gruppe.clone()),
        repo: t.hvem.as_ref().map(|h| h.repo.clone()),
        sist_gruppe: if t.sist_gruppe.is_empty() { app.o.org.clone() } else { t.sist_gruppe.clone() },
        ide: format!("/ide/?folder={}", kod_sti(&hugr::arbeidsmappe(app, aapent.as_deref()).to_string_lossy())),
        opptatt: opptatt(app, aapent.as_deref()),
        denne: samtaler::denne(app, &f, aapent.as_deref()),
        agent: hugr::gjeldende_agent(&f, &i, &t.agent),
        samtale: i.samtale.clone(),
        agenter: hugr::agentliste(&f, &i),
        selv: aapent.as_deref().is_some_and(|m| prosjekt::er_ravnkodr(app, &prosjekt::mappe(app, m))),
        container: t.container.clone(),
        i_drift: t.kjorte_ved_aapning && kjorer,
        stoppes_ved_bytte: !t.kjorte_ved_aapning && !t.behold && kjorer,
        bygg_venter: t.bygg_spurt.as_ref().is_some_and(|s| s.svar.is_none() && s.spurt.elapsed().as_secs() < crate::mcp::BYGG_SVARFRIST_SEK),
        web: t.web.clone().map(|w| WebUt { adresse: "/web/", egen: if app.o.web_adresse.is_empty() { "/web/".into() } else { app.o.web_adresse.clone() }, start: w.start }),
        lenker: aapent.as_deref().map(|m| prosjekt::lenker(&prosjekt::mappe(app, m))).unwrap_or_default(),
        bak: t.bak,
        varsel: t.varsel.clone(),
        aapent,
    })
}

pub async fn tilstand(State(app): State<Arc<App>>) -> Svar<TilstandUt> {
    Ok(Json(les_tilstand(&app).await?))
}

/// Prosjektgruppene: kontoene hos GitHub som appen er installert på.
pub async fn grupper(State(app): State<Arc<App>>) -> Svar<Vec<Gruppe>> {
    Ok(Json(app.gh.grupper().await?))
}

#[derive(Deserialize)]
pub struct GruppeInn {
    gruppe: String,
}

#[derive(Serialize)]
pub struct ProsjektUt {
    #[serde(flatten)]
    repo: Repo,
    /// Mappen i `~/dev`, når arbeidskopien finnes.
    mappe: Option<String>,
    /// Containere startet fra arbeidskopien kjører nå.
    kjorer: bool,
}

/// Prosjektene i en gruppe: repoene hos GitHub, og hva som finnes av
/// dem på raven.
pub async fn prosjekter(State(app): State<Arc<App>>, Query(g): Query<GruppeInn>) -> Svar<Vec<ProsjektUt>> {
    let gruppe = app.gh.gruppe(&g.gruppe).await?.navn;
    let nokkel = gruppe.to_lowercase();
    let husket = app.repoer.lock().await.get(&nokkel).filter(|(tid, _)| tid.elapsed() < Duration::from_secs(20)).map(|(_, liste)| liste.clone());
    let repoer = match husket {
        Some(liste) => liste,
        None => {
            let liste = app.gh.repoer(&gruppe).await?;
            app.repoer.lock().await.insert(nokkel.clone(), (std::time::Instant::now(), liste.clone()));
            liste
        }
    };
    let kopier = prosjekt::arbeidskopier(&app.o.dev);
    let kjorer = prosjekt::mapper_som_kjorer().await;
    Ok(Json(
        repoer
            .into_iter()
            .map(|repo| {
                let mappe = kopier.get(&format!("{nokkel}/{}", repo.navn.to_lowercase())).cloned();
                let sti = mappe.as_ref().map(|m| prosjekt::mappe(&app, m));
                ProsjektUt { kjorer: sti.is_some_and(|s| kjorer.iter().any(|k| k.starts_with(&s))), mappe, repo }
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct Nytt {
    gruppe: String,
    navn: String,
    beskrivelse: String,
}

pub async fn nytt(State(app): State<Arc<App>>, Json(n): Json<Nytt>) -> Svar<TilstandUt> {
    let a = app.clone();
    ferdig(async move { prosjekt::nytt(&a, &n.gruppe, n.navn.trim(), &n.beskrivelse).await }).await?;
    Ok(Json(les_tilstand(&app).await?))
}

pub async fn aapne(State(app): State<Arc<App>>, Path((gruppe, repo)): Path<(String, String)>) -> Svar<TilstandUt> {
    let a = app.clone();
    ferdig(async move { prosjekt::aapne(&a, &gruppe, &repo).await }).await?;
    Ok(Json(les_tilstand(&app).await?))
}

pub async fn lukk(State(app): State<Arc<App>>) -> Svar<TilstandUt> {
    let a = app.clone();
    ferdig(async move { prosjekt::lukk(&a).await }).await?;
    Ok(Json(les_tilstand(&app).await?))
}

#[derive(Deserialize)]
pub struct Bekreft {
    /// Brukeren har svart ja på «Er du sikker?».
    bekreftet: bool,
}

pub async fn slett(State(app): State<Arc<App>>, Path((gruppe, repo)): Path<(String, String)>, Json(b): Json<Bekreft>) -> Svar<Value> {
    if !b.bekreftet {
        return Err(Feil(StatusCode::BAD_REQUEST, "Slettingen er ikke bekreftet. Ingenting er slettet.".into()));
    }
    let (a, g, r) = (app.clone(), gruppe.clone(), repo.clone());
    ferdig(async move { prosjekt::slett(&a, &g, &r).await }).await?;
    Ok(Json(json!({ "slettet": format!("{gruppe}/{repo}") })))
}

/// Det som går tapt for godt hvis Prosjektet slettes: endringer som
/// ikke er committet, og commits som ikke er pushet.
pub async fn usikret(State(app): State<Arc<App>>, Path((gruppe, repo)): Path<(String, String)>) -> Svar<prosjekt::Usikret> {
    Ok(Json(prosjekt::usikret(&app, &gruppe, &repo).await?))
}

#[derive(Deserialize)]
pub struct LenkeInn {
    url: String,
}

/// Kan lenken vises i ruten til høyre? Gjelder bare lenkene i README
/// til Prosjektet som er åpent. Nettleseren sier ikke fra når en side
/// nekter å stå i en ramme, så det leses av svaret her.
pub async fn ramme(State(app): State<Arc<App>>, Query(l): Query<LenkeInn>) -> Svar<Value> {
    let (_, m) = aapent(&app).await?;
    if !prosjekt::lenker(&m).iter().any(|x| x.url == l.url) {
        return Err(Feil(StatusCode::BAD_REQUEST, "Lenken står ikke i README til Prosjektet.".into()));
    }
    // Ravnkodr vises over HTTPS, og nettleseren viser da ikke HTTP i en ramme.
    if !l.url.starts_with("https://") {
        return Ok(Json(json!({ "ramme": false })));
    }
    let nekter = match app.http.get(&l.url).timeout(Duration::from_secs(6)).send().await {
        Ok(svar) => {
            let hode = |navn: &str| svar.headers().get(navn).and_then(|v| v.to_str().ok()).unwrap_or_default().to_lowercase();
            !hode("x-frame-options").is_empty() || hode("content-security-policy").contains("frame-ancestors")
        }
        // Nås ikke siden herfra, kan nettleseren likevel nå den.
        Err(_) => false,
    };
    Ok(Json(json!({ "ramme": !nekter })))
}

/// Henter det nye fra GitHub inn i arbeidskopien.
pub async fn hent(State(app): State<Arc<App>>) -> Svar<Value> {
    Ok(Json(json!({ "git": ferdig(async move { prosjekt::hent(&app).await }).await? })))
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
    // Stripen laster editoren på nytt etter dette.
    hugr::skriv_alt(&app).await?;
    prosjekt::lagre_tilstand(&app).await;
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

pub async fn stopp(State(app): State<Arc<App>>) -> Json<Value> {
    let svar = hugr::kommando(&app, json!({ "kommando": "stopp" }), Duration::from_secs(5)).await;
    Json(json!({ "stoppet": svar.is_some() }))
}

/// Det som gjelder i Zoo Code nå: agenten, modellen, vakten og takene.
/// Viser om innstillingene er kommet fram til editoren.
pub async fn zoo(State(app): State<Arc<App>>) -> Svar<Value> {
    match hugr::kommando(&app, json!({ "kommando": "tilstand" }), Duration::from_secs(8)).await {
        Some(svar) => Ok(Json(svar)),
        None => Err(Feil(StatusCode::CONFLICT, "Ingen vindu er åpent mot Ravnkodr.".into())),
    }
}

#[derive(Deserialize)]
pub struct VisInn {
    /// «samtale» eller «filer».
    hva: String,
}

/// Viser filene i editoren, eller bare samtalen.
pub async fn vis(State(app): State<Arc<App>>, Json(v): Json<VisInn>) -> Svar<Value> {
    match hugr::kommando(&app, json!({ "kommando": "vis", "hva": v.hva }), Duration::from_secs(8)).await {
        Some(svar) if svar.get("ok").and_then(Value::as_bool) == Some(true) => Ok(Json(svar)),
        Some(svar) => Err(Feil(StatusCode::BAD_REQUEST, svar.get("feil").and_then(Value::as_str).unwrap_or("Editoren kunne ikke vise det.").to_string())),
        None => Err(Feil(StatusCode::CONFLICT, "Editoren svarte ikke.".into())),
    }
}

#[derive(Deserialize)]
pub struct OppdragInn {
    tekst: String,
}

/// Starter en ny samtale hos agenten som er valgt. Krever at et vindu
/// er åpent: Zoo Code arbeider bare da.
pub async fn oppdrag(State(app): State<Arc<App>>, Json(o): Json<OppdragInn>) -> Svar<Value> {
    if o.tekst.trim().is_empty() {
        return Err(Feil(StatusCode::BAD_REQUEST, "Oppdraget er tomt.".into()));
    }
    let f = innstillinger::les_fasit(&app)?;
    let i = innstillinger::les(&app, &f);
    let agent = hugr::gjeldende_agent(&f, &i, &app.t.lock().await.agent);
    let profil = f.agent(&agent).map(|a| a.trinn.clone()).unwrap_or_default();
    match hugr::kommando(&app, json!({ "kommando": "oppdrag", "tekst": o.tekst, "modus": agent, "profil": profil }), Duration::from_secs(8)).await {
        Some(svar) => Ok(Json(svar)),
        None => Err(Feil(StatusCode::CONFLICT, "Ingen vindu er åpent mot Ravnkodr. Zoo Code arbeider bare mens et vindu er åpent.".into())),
    }
}

/// Samtalene i Prosjektet som er åpent.
pub async fn samtaler(State(app): State<Arc<App>>) -> Svar<Vec<samtaler::SamtaleUt>> {
    Ok(Json(samtaler::liste(&app).await?))
}

pub async fn aapne_samtale(State(app): State<Arc<App>>, Path(id): Path<String>) -> Svar<Value> {
    samtaler::aapne(&app, &id).await?;
    Ok(Json(json!({ "aapnet": id })))
}

pub async fn slett_samtale(State(app): State<Arc<App>>, Path(id): Path<String>, Json(b): Json<Bekreft>) -> Svar<Value> {
    if !b.bekreftet {
        return Err(Feil(StatusCode::BAD_REQUEST, "Slettingen er ikke bekreftet. Ingenting er slettet.".into()));
    }
    let (a, i) = (app.clone(), id.clone());
    ferdig(async move { samtaler::slett(&a, &i).await }).await?;
    Ok(Json(json!({ "slettet": id })))
}

/// Σ-ene, planene og overleveringene i Prosjektet. `satt_inn` er de som
/// alt er satt inn i samtalen som står i ruten. `paa_raven` er Σ-ene
/// der samtalen de er laget av, fortsatt ligger hos Ravnkodr.
pub async fn sigmaer(State(app): State<Arc<App>>) -> Svar<Value> {
    let (repo, m) = aapent(&app).await?;
    let l = samtaler::les(&hugr::lager(&app, Some(&repo)));
    let satt_inn = samtaler::vises(&app, &l).and_then(|id| l.finn(&id).map(samtaler::satt_inn)).unwrap_or_default();
    let mut sigmaer = sigma::liste(&m);
    sigma::merk_ulagret(&m, &mut sigmaer).await;
    let paa_raven: Vec<&str> = sigmaer.iter().filter(|s| s.samtale.as_deref().is_some_and(|id| l.finn(id).is_some())).map(|s| s.sti.as_str()).collect();
    Ok(Json(json!({ "sigmaer": sigmaer, "satt_inn": satt_inn, "paa_raven": paa_raven })))
}

#[derive(Deserialize)]
pub struct SigmaSti {
    /// Stien i Prosjektets repo.
    sti: String,
}

pub async fn les_sigma(State(app): State<Arc<App>>, Query(s): Query<SigmaSti>) -> Svar<Value> {
    let (_, m) = aapent(&app).await?;
    Ok(Json(json!({ "sti": s.sti, "tekst": sigma::les(&m, &s.sti)? })))
}

pub async fn slett_sigma(State(app): State<Arc<App>>, Query(s): Query<SigmaSti>, Json(b): Json<Bekreft>) -> Svar<sigma::Svar> {
    if !b.bekreftet {
        return Err(Feil(StatusCode::BAD_REQUEST, "Slettingen er ikke bekreftet. Ingenting er slettet.".into()));
    }
    Ok(Json(ferdig(async move { sigma::slett(&app, &s.sti).await }).await?))
}

#[derive(Deserialize)]
pub struct SigmaSok {
    q: String,
}

/// Søk i tittelen, filnavnet og hele teksten.
pub async fn sok_sigma(State(app): State<Arc<App>>, Query(s): Query<SigmaSok>) -> Svar<Value> {
    let (_, m) = aapent(&app).await?;
    Ok(Json(json!({ "q": s.q, "treff": sigma::sok(&m, &s.q) })))
}

/// Committer og pusher en fil som ikke er hos GitHub.
pub async fn lagre_sigma(State(app): State<Arc<App>>, Json(s): Json<SigmaSti>) -> Svar<Value> {
    let sti = s.sti.clone();
    ferdig(async move { sigma::lagre(&app, &s.sti).await.map_err(anyhow::Error::msg) }).await?;
    Ok(Json(json!({ "lagret": sti })))
}

/// Σ-inn: setter en henvisning til fila i skrivefeltet til samtalen.
pub async fn sigma_inn(State(app): State<Arc<App>>, Json(s): Json<SigmaSti>) -> Svar<Value> {
    sigma::sett_inn(&app, &s.sti).await?;
    Ok(Json(json!({ "satt_inn": s.sti })))
}

#[derive(Deserialize)]
pub struct SigmaUt {
    /// Samtalen Σ-en lages av. Uten den: samtalen som står i ruten.
    #[serde(default)]
    samtale: Option<String>,
    /// Σ-ut sletter samtalen fra Ravnkodr. Stripen spør først.
    #[serde(default)]
    bekreftet: bool,
}

/// Σ-ut: skriver Σ-en av en samtale til `docs/sigma-historikk/`, pusher den, og
/// sletter samtalen fra Ravnkodr når Σ-en er hos GitHub.
pub async fn sigma_ut(State(app): State<Arc<App>>, Json(s): Json<SigmaUt>) -> Svar<sigma::Svar> {
    if !s.bekreftet {
        return Err(Feil(StatusCode::BAD_REQUEST, "Σ-ut sletter samtalen fra raven, og er ikke bekreftet. Ingenting er gjort.".into()));
    }
    Ok(Json(ferdig(async move { sigma::skriv(&app, s.samtale.as_deref()).await }).await?))
}

async fn aapent(app: &App) -> Result<(String, std::path::PathBuf), Feil> {
    let repo = app.t.lock().await.aapent.clone().ok_or_else(|| Feil(StatusCode::CONFLICT, "Ingen Prosjekt er åpent.".into()))?;
    let mappe = prosjekt::mappe(app, &repo);
    Ok((repo, mappe))
}

/// Det som er endret i arbeidskopien, og de siste commitene.
pub async fn endringer(State(app): State<Arc<App>>) -> Svar<Value> {
    let (_, m) = aapent(&app).await?;
    let git = |a: &'static [&'static str]| {
        let m = m.clone();
        async move { prosjekt::kjor("git", a, &m, 20).await.unwrap_or_else(|e| e) }
    };
    let diff = git(&["diff", "HEAD", "--no-color"]).await;
    Ok(Json(json!({
        "status": git(&["status", "--short", "--branch"]).await,
        "diff": if diff.len() > 400_000 { format!("{}\n… [resten er utelatt]", &diff[..diff.char_indices().nth(200_000).map_or(diff.len(), |(i, _)| i)]) } else { diff },
        "logg": git(&["log", "-15", "--pretty=%h  %ad  %s", "--date=format:%d.%m %H:%M"]).await,
    })))
}

/// Containeren til Prosjektet: tilstanden, det Docker skrev da den ble
/// bygget, og det den selv har skrevet.
pub async fn container(State(app): State<Arc<App>>) -> Svar<Value> {
    let (repo, m) = aapent(&app).await?;
    prosjekt::les_container(&app, &repo).await;
    let logg = if prosjekt::compose_fil(&m).is_some() {
        prosjekt::kjor("docker", &["compose", "logs", "--no-color", "--tail", "200"], &m, 20).await.unwrap_or_else(|e| e)
    } else {
        String::new()
    };
    let t = app.t.lock().await;
    Ok(Json(json!({ "container": t.container, "byggelogg": t.byggelogg, "logg": logg })))
}

#[derive(Deserialize)]
pub struct Handling {
    handling: String,
}

pub async fn container_handling(State(app): State<Arc<App>>, Json(h): Json<Handling>) -> Svar<Value> {
    let (repo, _) = aapent(&app).await?;
    match h.handling.as_str() {
        "start" => prosjekt::start_container(&app, &repo).await,
        "stopp" => {
            let a = app.clone();
            ferdig(async move { prosjekt::stopp_container(&a, &repo).await }).await?
        }
        // Det som er startet herfra, blir stående når Prosjektet forlates.
        "behold" => prosjekt::sett_behold(&app, true).await,
        "slipp" => prosjekt::sett_behold(&app, false).await,
        _ => return Err(Feil(StatusCode::BAD_REQUEST, "Ukjent handling.".into())),
    }
    Ok(Json(json!({ "container": app.t.lock().await.container })))
}

#[derive(Deserialize)]
pub struct ByggSvar {
    ja: bool,
}

/// Brukerens svar når en agent har bedt om å sette Prosjektet i drift.
pub async fn bygg_svar(State(app): State<Arc<App>>, Json(s): Json<ByggSvar>) -> Svar<Value> {
    let mut t = app.t.lock().await;
    match t.bygg_spurt.as_mut().filter(|b| b.svar.is_none() && b.spurt.elapsed().as_secs() < crate::mcp::BYGG_SVARFRIST_SEK) {
        Some(b) => b.svar = Some(s.ja),
        None => return Err(Feil(StatusCode::CONFLICT, "Ingen agent venter på svar om bygging nå.".into())),
    }
    Ok(Json(json!({ "ok": true })))
}

/// Bildene agentene har tatt av websiden til Prosjektet som er åpent.
pub async fn bevis(State(app): State<Arc<App>>) -> Svar<Vec<crate::nettleser::Bevis>> {
    let (repo, _) = aapent(&app).await?;
    Ok(Json(crate::nettleser::bevis(&app, &repo)))
}

pub async fn bevis_fil(State(app): State<Arc<App>>, Path(fil): Path<String>) -> Result<Response, Feil> {
    let (repo, _) = aapent(&app).await?;
    if !crate::nettleser::gyldig_bevis(&fil) {
        return Err(Feil(StatusCode::NOT_FOUND, "Fant ikke bildet.".into()));
    }
    let bytes = tokio::fs::read(crate::nettleser::bevismappe(&app, &repo).join(&fil)).await.map_err(|_| Feil(StatusCode::NOT_FOUND, "Fant ikke bildet.".into()))?;
    Ok(([(axum::http::header::CONTENT_TYPE, "image/png"), (axum::http::header::CACHE_CONTROL, "private, max-age=86400")], bytes).into_response())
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
/// adressen. Fila legges i innboksen til Prosjektet, og henvisningen
/// settes inn i skrivefeltet. Den sendes ikke.
pub async fn opplast(
    State(app): State<Arc<App>>,
    Query(q): Query<OpplastInn>,
    kropp: Result<axum::body::Bytes, axum::extract::rejection::BytesRejection>,
) -> Svar<OpplastSvar> {
    // axum stopper det som er over grensen, før hele fila er lest.
    let kropp = kropp.map_err(|e| {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            Feil(StatusCode::PAYLOAD_TOO_LARGE, format!("«{}» er for stor. Ravnkodr tar imot filer opp til {} MB.", q.navn, innboks::MAKS_BYTES / 1_048_576))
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
    let (repo, _) = aapent(&app).await?;
    Ok(Json(innboks::liste(&app, &repo)))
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

#[derive(Deserialize)]
pub struct TokenInn {
    /// Stien git spør om, for eksempel `Ravnkodr/prosjekt.git`.
    sti: String,
}

/// Tokenet git i containeren bruker. Bare for repoer i en
/// Prosjektgruppe, og bare fra containeren selv (se `adgang` i main.rs).
pub async fn git_token(State(app): State<Arc<App>>, Form(t): Form<TokenInn>) -> Result<String, Feil> {
    let nei = || Feil(StatusCode::FORBIDDEN, "Ravnkodr gir bare token for repoer i Prosjektgruppene.".into());
    let (eier, repo) = t.sti.trim_matches('/').split_once('/').ok_or_else(nei)?;
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    if !prosjekt::gyldig_navn(repo) || !prosjekt::gyldig_navn(eier) {
        return Err(nei());
    }
    let gruppe = app.gh.gruppe(eier).await.map_err(|_| nei())?;
    Ok(app.gh.repo_token(&gruppe.navn, repo).await?)
}

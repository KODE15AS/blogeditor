//! Alt Zoo Code og code-server leser: modellprofilene, modusene,
//! reglene og hvor samtalene lagres. Skrives ved oppstart, når et
//! Prosjekt åpnes og når innstillingene endres. Ingenting av det ligger
//! i Prosjektenes repoer eller arbeidskopier.

use std::{
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::{
    innstillinger::{self, Fasit, Innstillinger, Modell},
    prosjekt, App,
};

/// Modusene Zoo Code har fra før. De vises ikke, og får den sterke modellen.
const INNEBYGDE: [&str; 5] = ["code", "architect", "ask", "debug", "orchestrator"];

/// Kommandoene terminalen avviser mens Prosjektet som er åpent, er i
/// drift. De starter, stopper eller fjerner Compose-prosjektet i
/// mappen. Veien er verktøyet `bygg`, som spør brukeren først
/// (`mcp::bygg`).
///
/// Dette er en brems, ikke en vegg: Zoo Code sammenligner begynnelsen
/// av hver kommando med lista, så `docker compose -p prove up` slipper
/// gjennom. Det er med vilje: slik starter en sjekk sin egen utgave ved
/// siden av den som er i drift. `docker stop` og `docker rm` står ikke
/// i lista, fordi agentene rydder prøvecontainere med dem. Reglene til
/// agentene sier resten i klartekst.
///
/// Lista gjelder bare når vakten for ødeleggende kommandoer er av. Med
/// vakten på spør Zoo Code 3.98.3 bare dcg, og leser aldri lista
/// (prøvd 8.12.2026). Da er det `dcg_oppsett` som sperrer.
const SPERRET_I_DRIFT: [&str; 10] = [
    "docker compose up",
    "docker compose down",
    "docker compose stop",
    "docker compose restart",
    "docker compose rm",
    "docker compose kill",
    "docker-compose up",
    "docker-compose down",
    "docker-compose stop",
    "docker-compose restart",
];

/// Oppsettet til dcg, vakten for ødeleggende kommandoer. Mens
/// Prosjektet som er åpent, er i drift, er det `hugr/dcg/i-drift.toml`,
/// som sperrer det samme som `SPERRET_I_DRIFT`. Ellers er det tomt, så
/// dcg bruker det den har fra før. dcg leser fila for hver kommando.
fn dcg_oppsett(app: &App, i_drift: bool) -> Result<String> {
    if !i_drift {
        return Ok("# Skrevet av Ravnkodr. Prosjektet som er åpent, er ikke i drift: ingenting er sperret utover det dcg har fra før.\n".into());
    }
    let kilde = app.o.hugr.join("dcg/i-drift.toml");
    std::fs::read_to_string(&kilde).map_err(|e| anyhow::anyhow!("{} lot seg ikke lese: {e}", kilde.display()))
}

fn ravnkodr_hjem(app: &App) -> PathBuf {
    app.o.hjem.join(".ravnkodr")
}

/// Der Zoo Code lagrer samtalene: hos Ravnkodr, én mappe per Prosjekt,
/// med samme navn som arbeidskopien i `~/dev`. Ingenting legges i
/// repoet: i en Drengr i drift er `data/` tjenestens egne data.
pub fn lager(app: &App, repo: Option<&str>) -> PathBuf {
    match repo {
        Some(r) => app.o.data.join("samtaler").join(r),
        None => app.o.data.join("zoo-uten-prosjekt"),
    }
}

/// Mappen code-server åpner: Prosjektet, eller en tom mappe.
pub fn arbeidsmappe(app: &App, repo: Option<&str>) -> PathBuf {
    match repo {
        Some(r) => prosjekt::mappe(app, r),
        None => ravnkodr_hjem(app).join("tom"),
    }
}

fn skriv(sti: &Path, innhold: &str, hemmelig: bool) -> Result<()> {
    if let Some(mappe) = sti.parent() {
        std::fs::create_dir_all(mappe)?;
    }
    // Skrives ferdig før den får navnet sitt, så den aldri leses halv.
    let midlertidig = sti.with_extension("tmp");
    std::fs::write(&midlertidig, innhold)?;
    if hemmelig {
        std::fs::set_permissions(&midlertidig, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&midlertidig, sti)?;
    Ok(())
}

/// Git i containeren: hvem som committer, og hvor tokenet kommer fra.
/// Git spør tjeneren om et token for repoet det gjelder, hver gang.
pub async fn git_oppsett(app: &App) -> Result<()> {
    let hjelper = ravnkodr_hjem(app).join("git-token");
    skriv(
        &hjelper,
        &format!(
            r#"#!/bin/sh
# Gir git et token for repoet det spør om. Tokenet gjelder bare det
# repoet og varer en time. Skrevet av tjeneren til Ravnkodr.
[ "$1" = "get" ] || exit 0
sti=""
while IFS='=' read -r nokkel verdi; do
  [ "$nokkel" = "path" ] && sti="$verdi"
done
token=$(curl -fsS -m 20 -X POST "http://127.0.0.1:{port}/intern/git-token" --data-urlencode "sti=$sti") || {{
  echo "Ravnkodr ga ikke noe token for $sti" >&2
  exit 1
}}
echo "username=x-access-token"
echo "password=$token"
"#,
            port = app.o.port
        ),
        false,
    )?;
    std::fs::set_permissions(&hjelper, std::fs::Permissions::from_mode(0o700))?;
    let hjelper = hjelper.to_string_lossy().to_string();
    // Arbeidskopiene i ~/dev har SSH-adresser (norm «cursor»), og
    // containeren har ingen SSH-nøkkel. Git skriver dem om til HTTPS, og
    // henter da tokenet fra tjeneren som for alt annet.
    let _ = prosjekt::kjor("git", &["config", "--global", "--unset-all", "url.https://github.com/.insteadOf"], &app.o.hjem, 10).await;
    for forstavelse in [format!("git@{}:", app.o.git_alias), format!("{}:", app.o.git_alias), "git@github.com:".to_string(), "ssh://git@github.com/".to_string()] {
        prosjekt::kjor("git", &["config", "--global", "--add", "url.https://github.com/.insteadOf", &forstavelse], &app.o.hjem, 10).await.map_err(anyhow::Error::msg)?;
    }
    for (nokkel, verdi) in [
        ("user.name", "Ravnkodr"),
        ("user.email", "ravnkodr@kode15.app"),
        ("init.defaultBranch", "main"),
        ("credential.https://github.com.helper", hjelper.as_str()),
        // Git sender med stien til repoet, så tokenet kan gjelde bare det.
        ("credential.https://github.com.useHttpPath", "true"),
    ] {
        prosjekt::kjor("git", &["config", "--global", "--replace-all", nokkel, verdi], &app.o.hjem, 10).await.map_err(anyhow::Error::msg)?;
    }
    Ok(())
}

#[derive(Serialize)]
pub struct AgentIListe {
    pub modus: String,
    pub navn: String,
    pub gjor: String,
    pub trinn: String,
    pub modell: String,
    pub tenkenivaa: String,
    /// Modusen i Zoo Code agenten svarer til, når den har en.
    pub tilsvarer: String,
    /// Det agenten kan gjøre, i klartekst.
    pub verktoy: Vec<String>,
    pub rolle: String,
}

/// Verktøygruppene til en modus i Zoo Code, slik Jørn leser dem.
fn verktoy(a: &innstillinger::Agent) -> Vec<String> {
    let mut ut = Vec::new();
    for g in &a.grupper {
        let (navn, grense) = match g {
            Value::String(n) => (n.as_str(), None),
            Value::Array(d) => (d.first().and_then(Value::as_str).unwrap_or_default(), d.get(1).and_then(|v| v.get("description")).and_then(Value::as_str)),
            _ => continue,
        };
        let tekst = match navn {
            "read" => "leser filer".to_string(),
            "edit" => "skriver filer".to_string(),
            "command" => "kjører kommandoer".to_string(),
            "mcp" => match &a.mcp {
                Some(tjenere) => tjenere.iter().map(|t| crate::mcp::om(t)).collect::<Vec<_>>().join(", "),
                None => "MCP-verktøy".to_string(),
            },
            "browser" => "nettleser".to_string(),
            annet => annet.to_string(),
        };
        ut.push(match grense {
            Some(g) => format!("{tekst} ({})", g.to_lowercase()),
            None => tekst,
        });
    }
    // Det alle modusene har.
    ut.push(if a.grupper.is_empty() { "deler ut deloppgaver, spør og melder seg ferdig".to_string() } else { "spør og melder seg ferdig".to_string() });
    ut
}

pub fn agentliste(f: &Fasit, i: &Innstillinger) -> Vec<AgentIListe> {
    f.agenter
        .iter()
        .map(|a| AgentIListe {
            modus: a.modus.clone(),
            navn: a.navn.clone(),
            gjor: a.gjor.clone(),
            trinn: a.trinn.clone(),
            modell: i.trinn[&a.trinn].modell.clone(),
            tenkenivaa: i.trinn[&a.trinn].tenkenivaa.clone(),
            tilsvarer: a.tilsvarer.clone(),
            verktoy: verktoy(a),
            rolle: a.rolle.clone(),
        })
        .collect()
}

/// Agenten neste samtale starter hos. Når Jørn bare snakker med
/// Dirigent, er det alltid Dirigent.
pub fn gjeldende_agent(f: &Fasit, i: &Innstillinger, onsket: &str) -> String {
    if i.samtale == "velg" && f.agent(onsket).is_some() {
        onsket.to_string()
    } else {
        f.dirigent.clone()
    }
}

/// Det lengste svaret en agent får gi i ett kall, i tokens.
const MAKS_SVAR: u64 = 64_000;

fn profil(app: &App, trinn: &str, i: &Innstillinger, modeller: &[Modell]) -> Value {
    let valgt = &i.trinn[trinn];
    let m = modeller.iter().find(|m| m.id == valgt.modell);
    let mut info = json!({
        // Sendes som max_completion_tokens i hvert kall, og tenkingen
        // teller med. Med 16 384 brukte Claude Opus 5.5 på tenkenivå
        // «high» hele svaret på å tenke når den skulle skrive en plan,
        // og Zoo Code prøvde på nytt i løkke (8.12.2026). Grensen er
        // derfor den modellen oppgir, men høyst 64 000.
        "maxTokens": m.and_then(|m| m.maks_ut).map(|n| n.min(MAKS_SVAR)).unwrap_or(16_384),
        "contextWindow": m.map(|m| m.kontekst).unwrap_or(200_000),
        "supportsImages": m.map(|m| m.bilder).unwrap_or(true),
        // Zoo Code merker da systemteksten og de to siste meldingene, og
        // leverandøren gjenbruker alt fram til merket i neste kall. Bare
        // Anthropic trenger merket. Hos Gemini lager merket et eget, dyrere
        // lager, så det settes ikke der.
        "supportsPromptCache": m.map(|m| m.merker_mellomlager).unwrap_or(false),
        // Prisene gjør at taket på kostnad teller riktig.
        "inputPrice": m.map(|m| m.pris_inn).unwrap_or(0.0),
        "outputPrice": m.map(|m| m.pris_ut).unwrap_or(0.0),
    });
    if let Some(les) = m.and_then(|m| m.pris_les) {
        info["cacheReadsPrice"] = json!(les);
    }
    if let Some(skriv) = m.and_then(|m| m.pris_skriv) {
        info["cacheWritesPrice"] = json!(skriv);
    }
    // Lange kall koster mer hos noen modeller. Det som leses fra og
    // skrives til mellomlageret, følger prisen inn (målt mot Opper med
    // Claude Haiku 5.5).
    if let Some(t) = m.and_then(|m| m.tillegg) {
        info["longContextPricing"] = json!({
            "thresholdTokens": t.over,
            "inputPriceMultiplier": t.inn,
            "outputPriceMultiplier": t.ut,
            "cacheReadsPriceMultiplier": t.inn,
            "cacheWritesPriceMultiplier": t.inn,
        });
    }
    let mut p = json!({
        "apiProvider": "openai",
        "openAiBaseUrl": app.o.opper_base,
        "openAiApiKey": app.o.opper_nokkel,
        "openAiModelId": valgt.modell,
        "diffEnabled": true,
        "consecutiveMistakeLimit": 3,
        "id": format!("ravnkodr-{trinn}"),
    });
    // Tenkenivået sendes som reasoning_effort i hvert kall.
    if !valgt.tenkenivaa.is_empty() {
        info["supportsReasoningEffort"] = json!(true);
        info["reasoningEffort"] = json!(valgt.tenkenivaa);
        p["enableReasoningEffort"] = json!(true);
        p["reasoningEffort"] = json!(valgt.tenkenivaa);
    }
    p["openAiCustomModelInfo"] = info;
    p
}

fn moduser(f: &Fasit) -> Vec<Value> {
    f.agenter
        .iter()
        .map(|a| {
            let mut m = json!({
                "slug": a.modus,
                "name": a.navn,
                "roleDefinition": a.rolle,
                "whenToUse": a.gjor,
                "description": a.gjor,
                "groups": a.grupper,
                "source": "global",
            });
            if let Some(mcp) = &a.mcp {
                m["allowedMcpServers"] = json!(mcp);
            }
            m
        })
        .collect()
}

/// Id-en til kunngjøringen i utgaven av Zoo Code som står i imaget.
/// Uten den dekker kunngjøringen flaten til den er lukket.
fn kunngjoring(app: &App) -> Option<String> {
    let t = std::fs::read_to_string(app.o.hjem.join(".local/share/ravnkodr-zoo.json")).ok()?;
    serde_json::from_str::<Value>(&t).ok()?.get("kunngjoring")?.as_str().map(str::to_string)
}

fn zoo_innstillinger(app: &App, f: &Fasit, i: &Innstillinger, modeller: &[Modell], agent: &str, i_drift: bool) -> Value {
    let mut profiler = Map::new();
    for t in &f.trinn {
        profiler.insert(t.clone(), profil(app, t, i, modeller));
    }
    let mut kobling = Map::new();
    for modus in INNEBYGDE {
        kobling.insert(modus.to_string(), json!(format!("ravnkodr-{}", f.trinn[0])));
    }
    for a in &f.agenter {
        kobling.insert(a.modus.clone(), json!(format!("ravnkodr-{}", a.trinn)));
    }
    let trinn = f.agent(agent).map(|a| a.trinn.clone()).unwrap_or_else(|| f.trinn[0].clone());
    let mut globalt = json!({
        "mode": agent,
        "telemetrySetting": "disabled",
        "customModes": moduser(f),
        // Ravnkodr har full tilgang (Jørn 4.12.2026): ingenting venter
        // på et ja. Det som bremser, er sikkerhetsvakten og takene.
        "autoApprovalEnabled": true,
        "alwaysAllowReadOnly": true,
        "alwaysAllowReadOnlyOutsideWorkspace": true,
        "alwaysAllowWrite": true,
        "alwaysAllowWriteOutsideWorkspace": true,
        "alwaysAllowWriteProtected": true,
        "alwaysAllowExecute": true,
        "allowedCommands": ["*"],
        // Den lengste av de to listene som passer, avgjør. Tom liste
        // når Prosjektet ikke er i drift: da er ingenting sperret.
        "deniedCommands": if i_drift { SPERRET_I_DRIFT.to_vec() } else { Vec::new() },
        "alwaysAllowMcp": true,
        "mcpEnabled": true,
        "alwaysAllowSubtasks": true,
        "alwaysAllowModeSwitch": true,
        // Et spørsmål til brukeren skal vente på brukeren.
        "alwaysAllowFollowupQuestions": false,
        // Med vakten på går en avvist kommando tilbake til modellen
        // med grunnen, i stedet for å bli et spørsmål.
        "destructiveCommandGuardEnabled": i.vakt,
        "alwaysDenyUnapprovedCommands": i.vakt,
        "allowedMaxRequests": i.tak_kall,
        "allowedMaxCost": i.tak_kostnad,
        "enableCheckpoints": false,
        // Zoo Code skriver filene rett på disken. Uten denne åpner den
        // en diff-visning foran samtalen for hver fil.
        "experiments": { "preventFocusDisruption": true },
    });
    if let Some(id) = kunngjoring(app) {
        globalt["lastShownAnnouncementId"] = json!(id);
    }
    json!({
        "providerProfiles": {
            "currentApiConfigName": trinn,
            "apiConfigs": profiler,
            "modeApiConfigs": kobling,
        },
        "globalSettings": globalt,
    })
}

fn bruker_innstillinger(app: &App, repo: Option<&str>) -> Value {
    json!({
        // Blankt UI: bare samtalen vises.
        "workbench.activityBar.location": "hidden",
        "workbench.statusBar.visible": false,
        // Ingen linje over samtalen i editoren: den tegner stripen selv.
        "workbench.editor.showTabs": "none",
        "workbench.editor.editorActionsLocation": "hidden",
        "window.menuBarVisibility": "hidden",
        "workbench.tips.enabled": false,
        "workbench.layoutControl.enabled": false,
        "window.commandCenter": false,
        "workbench.startupEditor": "none",
        "security.workspace.trust.enabled": false,
        "files.autoSave": "afterDelay",
        "telemetry.telemetryLevel": "off",
        "update.mode": "none",
        "extensions.ignoreRecommendations": true,
        "chat.commandCenter.enabled": false,
        "chat.agent.enabled": false,
        "chat.disableAIFeatures": true,
        "github.gitAuthentication": false,
        "git.autofetch": false,
        "terminal.integrated.cwd": arbeidsmappe(app, repo),
        "zoo-code.customStoragePath": lager(app, repo),
        "zoo-code.autoImportSettingsPath": app.o.hjem.join("zoo-settings.json"),
    })
}

fn skriv_regler(app: &App, f: &Fasit, i: &Innstillinger) -> Result<()> {
    let roo = app.o.hjem.join(".roo");
    std::fs::create_dir_all(&roo)?;
    for post in std::fs::read_dir(&roo)?.flatten() {
        let navn = post.file_name().to_string_lossy().to_string();
        if navn == "rules" || navn.starts_with("rules-") {
            std::fs::remove_dir_all(post.path())?;
        }
    }
    let kilde = app.o.hugr.join("regler");
    let mut par = vec![(kilde.join("felles"), roo.join("rules"))];
    for a in &f.agenter {
        par.push((kilde.join(&a.modus), roo.join(format!("rules-{}", a.modus))));
    }
    for (fra, til) in par {
        let Ok(filer) = std::fs::read_dir(&fra) else { continue };
        std::fs::create_dir_all(&til)?;
        for fil in filer.flatten() {
            let navn = fil.file_name().to_string_lossy().to_string();
            let ledd: Vec<&str> = navn.split('.').collect();
            // `<navn>.fast.md` og `<navn>.dirigent.md` gjelder bare den
            // rekkefølgen som er valgt, og legges ut som `<navn>.md`.
            let ut = match ledd.as_slice() {
                [forst, variant, "md"] if ["fast", "dirigent"].contains(variant) => {
                    if *variant != i.rekkefolge {
                        continue;
                    }
                    format!("{forst}.md")
                }
                _ => navn.clone(),
            };
            std::fs::copy(fil.path(), til.join(ut))?;
        }
    }
    // Reglene for Σ-er, planer og overleveringer har én kilde, som også
    // leses av folk: docs/sigma-og-planer.md. Alle agentene får den.
    let kilde = app.o.hugr.parent().unwrap_or(&app.o.hugr).join("docs/sigma-og-planer.md");
    std::fs::copy(&kilde, roo.join("rules/10-sigma-og-planer.md")).map_err(|e| anyhow::anyhow!("{} lot seg ikke lese: {e}", kilde.display()))?;
    Ok(())
}

/// Skriver alt på nytt fra fasiten og innstillingene. Zoo Code leser
/// modellprofilene og modusene når vinduet lastes.
pub async fn skriv_alt(app: &App) -> Result<()> {
    let f = innstillinger::les_fasit(app)?;
    let i = innstillinger::les(app, &f);
    let modeller = innstillinger::modeller(app).await;
    let (repo, agent, i_drift) = {
        let mut t = app.t.lock().await;
        t.agent = gjeldende_agent(&f, &i, &t.agent);
        (t.aapent.clone(), t.agent.clone(), t.aapent.is_some() && t.kjorte_ved_aapning)
    };
    let repo = repo.as_deref();

    std::fs::create_dir_all(ravnkodr_hjem(app).join("tom"))?;
    std::fs::create_dir_all(ravnkodr_hjem(app).join("kommando"))?;
    skriv(&app.o.hjem.join("zoo-settings.json"), &serde_json::to_string_pretty(&zoo_innstillinger(app, &f, &i, &modeller, &agent, i_drift))?, true)?;
    skriv(&app.o.hjem.join(".config/dcg/config.toml"), &dcg_oppsett(app, i_drift)?, false)?;
    skriv(
        &app.o.hjem.join(".local/share/code-server/User/settings.json"),
        &serde_json::to_string_pretty(&bruker_innstillinger(app, repo))?,
        false,
    )?;
    skriv_regler(app, &f, &i)?;
    skriv_agent(app, &f, &agent)?;

    // Fila med modusene og MCP-tjenerne ligger i lageret, og lageret
    // følger Prosjektet. De skrives derfor hos hvert Prosjekt som åpnes.
    let innst = lager(app, repo).join("settings");
    skriv(&innst.join("custom_modes.yaml"), &serde_json::to_string_pretty(&json!({ "customModes": moduser(&f) }))?, false)?;
    skriv(
        &innst.join("mcp_settings.json"),
        &serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "ravnkodr": {
                    "type": "streamable-http",
                    "url": format!("http://127.0.0.1:{}/mcp", app.o.port),
                    "alwaysAllow": ["sjekk", "bygg"],
                    // Sekunder. Zoo Code gir ellers opp etter ett minutt,
                    // og en bygging tar lengre tid enn det.
                    "timeout": 1800,
                    "disabled": false,
                },
                // En egen tjener, så Arkitekt kan lagre planer uten å
                // få verktøyene for sjekk og bygging.
                "ravnkodr-dok": {
                    "type": "streamable-http",
                    "url": format!("http://127.0.0.1:{}/mcp/dok", app.o.port),
                    "alwaysAllow": ["lagre"],
                    "timeout": 300,
                    "disabled": false,
                },
                // Agentene som leser kode, skriver en Σ om et emne her.
                "ravnkodr-sigma": {
                    "type": "streamable-http",
                    "url": format!("http://127.0.0.1:{}/mcp/sigma", app.o.port),
                    "alwaysAllow": ["sigma"],
                    "timeout": 300,
                    "disabled": false,
                },
                // Websiden til Prosjektet, brukt som et menneske.
                "ravnkodr-nettleser": {
                    "type": "streamable-http",
                    "url": format!("http://127.0.0.1:{}/mcp/nettleser", app.o.port),
                    "alwaysAllow": ["aapne", "klikk", "skriv", "velg", "se", "bilde"],
                    "timeout": 120,
                    "disabled": false,
                }
            }
        }))?,
        false,
    )?;
    Ok(())
}

/// Agenten neste samtale starter hos, til utvidelsen i code-server.
fn skriv_agent(app: &App, f: &Fasit, agent: &str) -> Result<()> {
    let trinn = f.agent(agent).map(|a| a.trinn.as_str()).unwrap_or(f.trinn[0].as_str());
    skriv(&ravnkodr_hjem(app).join("agent.json"), &json!({ "modus": agent, "profil": trinn }).to_string(), false)
}

/// Bytter agenten neste samtale starter hos.
pub async fn sett_agent(app: &App, onsket: &str) -> Result<String> {
    let f = innstillinger::les_fasit(app)?;
    let i = innstillinger::les(app, &f);
    let agent = gjeldende_agent(&f, &i, onsket);
    app.t.lock().await.agent = agent.clone();
    skriv_agent(app, &f, &agent)?;
    prosjekt::lagre_tilstand(app).await;
    Ok(agent)
}

/// Ber utvidelsen i code-server gjøre noe med Zoo Code, og venter på
/// svaret. `None` når ikke noe vindu er åpent: da er kommandoen fjernet
/// igjen, så den ikke utføres senere.
pub async fn kommando(app: &App, k: Value, vent: Duration) -> Option<Value> {
    let mappe = ravnkodr_hjem(app).join("kommando");
    let nr = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_nanos();
    let fil = mappe.join(format!("{nr}.json"));
    let svar = mappe.join(format!("{nr}.svar"));
    skriv(&fil, &k.to_string(), false).ok()?;
    let frist = tokio::time::Instant::now() + vent;
    loop {
        if let Ok(t) = std::fs::read_to_string(&svar) {
            let _ = std::fs::remove_file(&svar);
            return serde_json::from_str(&t).ok();
        }
        if tokio::time::Instant::now() >= frist {
            // Er fila borte, har et vindu tatt kommandoen. Da kommer svaret.
            if std::fs::remove_file(&fil).is_ok() {
                return None;
            }
            if tokio::time::Instant::now() >= frist + Duration::from_secs(20) {
                return None;
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

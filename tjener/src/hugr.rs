//! Alt Zoo Code og code-server leser: modellprofilene, modusene,
//! reglene og hvor samtalene lagres. Skrives ved oppstart og når
//! innstillingene endres.
//!
//! Her står også sperren som gjør at agentene bare hjelper med
//! innholdet: hver modus har bare gruppen `mcp`, modusene Zoo Code har
//! fra før, er skrevet over med tomme, og ingenting godkjennes
//! automatisk utenom MCP-verktøyene til Blogeditor.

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
    mcp, App,
};

/// Modusene Zoo Code har fra før. De har terminal og filer, og skrives
/// derfor over med moduser uten verktøy (`moduser`).
const INNEBYGDE: [&str; 5] = ["code", "architect", "ask", "debug", "orchestrator"];

/// Nøkkelen Zoo Code sender. Den ekte legges på av `proxy::opper`.
const NOKKEL_UTEN_VERDI: &str = "legges-paa-av-blogeditor";

fn blogeditor_hjem(app: &App) -> PathBuf {
    app.o.hjem.join(".blogeditor")
}

/// Der Zoo Code lagrer samtalene.
pub fn lager(app: &App) -> PathBuf {
    app.o.data.join("samtaler")
}

/// Mappen code-server åpner: en tom mappe. Agentene har ingen filer.
pub fn arbeidsmappe(app: &App) -> PathBuf {
    blogeditor_hjem(app).join("tom")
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

#[derive(Serialize)]
pub struct AgentIListe {
    pub modus: String,
    pub navn: String,
    pub gjor: String,
    pub trinn: String,
    pub modell: String,
    pub tenkenivaa: String,
    /// Det agenten kan gjøre, i klartekst.
    pub verktoy: Vec<String>,
    pub rolle: String,
}

/// MCP-tjeneren agenten får: den som bare leser, eller den med alt.
fn mcp_tjener(a: &innstillinger::Agent) -> &'static str {
    if a.bare_lese {
        mcp::NAVN_LES
    } else {
        mcp::NAVN
    }
}

/// Det en agent kan gjøre, slik brukeren leser det.
fn verktoy(a: &innstillinger::Agent, dirigent: bool) -> Vec<String> {
    let mut ut = Vec::new();
    if a.grupper.iter().any(|g| g.as_str() == Some("mcp")) {
        ut.push(mcp::om(mcp_tjener(a)));
    }
    ut.push(if a.grupper.is_empty() || dirigent { "deler ut oppgaver til de andre agentene, spør og melder seg ferdig".to_string() } else { "spør og melder seg ferdig".to_string() });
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
            verktoy: verktoy(a, a.modus == f.dirigent),
            rolle: a.rolle.clone(),
        })
        .collect()
}

/// Agenten neste samtale starter hos. Når brukeren ikke velger selv, er
/// det alltid hovedagenten (`dirigent` i fasiten).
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
        // teller med. Grensen er den modellen oppgir, men høyst 64 000.
        "maxTokens": m.and_then(|m| m.maks_ut).map(|n| n.min(MAKS_SVAR)).unwrap_or(16_384),
        "contextWindow": m.map(|m| m.kontekst).unwrap_or(200_000),
        "supportsImages": m.map(|m| m.bilder).unwrap_or(true),
        // Zoo Code merker da systemteksten og de to siste meldingene, og
        // leverandøren gjenbruker alt fram til merket i neste kall. Bare
        // Anthropic trenger merket.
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
        // Zoo Code kaller tjeneren, som legger på nøkkelen og sender
        // kallet til Opper (`proxy::opper`). Nøkkelen står aldri her.
        "openAiBaseUrl": format!("http://127.0.0.1:{}/intern/opper", app.o.port),
        "openAiApiKey": NOKKEL_UTEN_VERDI,
        "openAiModelId": valgt.modell,
        "diffEnabled": false,
        "consecutiveMistakeLimit": 3,
        "id": format!("blogeditor-{trinn}"),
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

/// Modusene i Zoo Code: én per agent, og en tom for hver av dem Zoo
/// Code har fra før. En egen modus med samme navn (`slug`) erstatter
/// den innebygde, så ingen modus har terminal eller filer.
fn moduser(f: &Fasit) -> Vec<Value> {
    let mut ut: Vec<Value> = f
        .agenter
        .iter()
        .map(|a| {
            json!({
                "slug": a.modus,
                "name": a.navn,
                "roleDefinition": a.rolle,
                "whenToUse": a.gjor,
                "description": a.gjor,
                "groups": a.grupper,
                "allowedMcpServers": [mcp_tjener(a)],
                "source": "global",
            })
        })
        .collect();
    for slug in INNEBYGDE {
        ut.push(json!({
            "slug": slug,
            "name": format!("Ikke i bruk ({slug})"),
            "roleDefinition": "Denne modusen er ikke i bruk i Blogeditor. Si til brukeren at agenten velges med knappene over skrivefeltet, og gjør ingenting annet.",
            "whenToUse": "Aldri. Modusen er ikke i bruk i Blogeditor.",
            "description": "Ikke i bruk i Blogeditor.",
            "groups": [],
            "allowedMcpServers": [],
            "source": "global",
        }));
    }
    ut
}

/// Id-en til kunngjøringen i utgaven av Zoo Code som står i imaget.
/// Uten den dekker kunngjøringen flaten til den er lukket.
fn kunngjoring(app: &App) -> Option<String> {
    let t = std::fs::read_to_string(app.o.hjem.join(".local/share/blogeditor-zoo.json")).ok()?;
    serde_json::from_str::<Value>(&t).ok()?.get("kunngjoring")?.as_str().map(str::to_string)
}

fn zoo_innstillinger(app: &App, f: &Fasit, i: &Innstillinger, modeller: &[Modell], agent: &str) -> Value {
    let mut profiler = Map::new();
    for t in &f.trinn {
        profiler.insert(t.clone(), profil(app, t, i, modeller));
    }
    let mut kobling = Map::new();
    for modus in INNEBYGDE {
        kobling.insert(modus.to_string(), json!(format!("blogeditor-{}", f.trinn[0])));
    }
    for a in &f.agenter {
        kobling.insert(a.modus.clone(), json!(format!("blogeditor-{}", a.trinn)));
    }
    let trinn = f.agent(agent).map(|a| a.trinn.clone()).unwrap_or_else(|| f.trinn[0].clone());
    let mut globalt = json!({
        "mode": agent,
        "telemetrySetting": "disabled",
        "customModes": moduser(f),
        // Agentene har bare MCP-verktøyene til Blogeditor. De godkjennes
        // uten spørsmål, så hjelpen kommer med en gang. Alt annet er
        // av: ingen modus har lesing, skriving eller terminal, og skulle
        // Zoo Code likevel be om det, er svaret nei.
        "autoApprovalEnabled": true,
        "alwaysAllowReadOnly": false,
        "alwaysAllowReadOnlyOutsideWorkspace": false,
        "alwaysAllowWrite": false,
        "alwaysAllowWriteOutsideWorkspace": false,
        "alwaysAllowWriteProtected": false,
        "alwaysAllowExecute": false,
        "allowedCommands": [],
        "deniedCommands": ["*"],
        "alwaysDenyUnapprovedCommands": true,
        "alwaysAllowMcp": true,
        "mcpEnabled": true,
        "alwaysAllowSubtasks": true,
        "alwaysAllowModeSwitch": true,
        // Et spørsmål til brukeren skal vente på brukeren.
        "alwaysAllowFollowupQuestions": false,
        "allowedMaxRequests": i.tak_kall,
        "allowedMaxCost": i.tak_kostnad,
        "enableCheckpoints": false,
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

fn bruker_innstillinger(app: &App) -> Value {
    json!({
        // Blankt UI: bare samtalen vises.
        "workbench.activityBar.location": "hidden",
        "workbench.statusBar.visible": false,
        // Ingen linje over samtalen: flaten tegner den selv.
        "workbench.editor.showTabs": "none",
        "workbench.editor.editorActionsLocation": "hidden",
        "window.menuBarVisibility": "hidden",
        "workbench.tips.enabled": false,
        "workbench.layoutControl.enabled": false,
        "window.commandCenter": false,
        "workbench.startupEditor": "none",
        // Samtalen tegnes av Zoo Code med fargene til VS Code. Disse er
        // fargene i KODE15s web-profil (norm «web-profil»), så samtalen
        // og editoren ser ut som én flate.
        "workbench.colorTheme": "Default Light Modern",
        "workbench.colorCustomizations": {
            "focusBorder": "#77838C",
            "foreground": "#233038",
            "descriptionForeground": "#77838C",
            "editor.background": "#FFFFFF",
            "sideBar.background": "#FFFFFF",
            "sideBar.foreground": "#233038",
            "input.background": "#FFFFFF",
            "input.foreground": "#233038",
            "input.border": "#DBDBDB",
            "input.placeholderForeground": "#959593",
            "button.background": "#BBAD9A",
            "button.foreground": "#FFFFFF",
            "button.hoverBackground": "#B2A592",
            "button.secondaryBackground": "#F4F5F7",
            "button.secondaryForeground": "#525D65",
            "button.secondaryHoverBackground": "#DBDBDB",
            "textLink.foreground": "#525D65",
            "textLink.activeForeground": "#233038",
            "progressBar.background": "#BBAD9A",
            "badge.background": "#BBAD9A",
            "badge.foreground": "#FFFFFF",
            "list.hoverBackground": "#F4F5F7",
            "list.activeSelectionBackground": "#F4F5F7",
            "list.activeSelectionForeground": "#233038",
            "widget.border": "#DBDBDB",
            "editorWidget.border": "#DBDBDB",
        },
        "security.workspace.trust.enabled": false,
        "telemetry.telemetryLevel": "off",
        "update.mode": "none",
        "extensions.ignoreRecommendations": true,
        "chat.commandCenter.enabled": false,
        "chat.agent.enabled": false,
        "chat.disableAIFeatures": true,
        "github.gitAuthentication": false,
        "git.enabled": false,
        "git.autofetch": false,
        "terminal.integrated.cwd": arbeidsmappe(app),
        // Ingen terminal for menneskene heller. Åpnes en likevel, får den
        // et skall som avslutter med en gang. Nøkkelen til Opper når den
        // uansett ikke (main.rs, bli_vanlig_bruker).
        "terminal.integrated.profiles.linux": { "Ingen terminal": { "path": "/usr/sbin/nologin" } },
        "terminal.integrated.defaultProfile.linux": "Ingen terminal",
        "terminal.integrated.automationProfile.linux": { "path": "/usr/sbin/nologin" },
        "zoo-code.customStoragePath": lager(app),
        "zoo-code.autoImportSettingsPath": app.o.hjem.join("zoo-settings.json"),
    })
}

/// Tastene som åpner terminalen eller kommandolinjen i code-server, er tatt bort.
fn hurtigtaster() -> Value {
    let bort = [
        ("ctrl+`", "workbench.action.terminal.toggleTerminal"),
        ("ctrl+shift+`", "workbench.action.terminal.new"),
        ("ctrl+shift+c", "workbench.action.terminal.openNativeConsole"),
        ("ctrl+j", "workbench.action.togglePanel"),
        ("f1", "workbench.action.showCommands"),
        ("ctrl+shift+p", "workbench.action.showCommands"),
        ("ctrl+p", "workbench.action.quickOpen"),
        ("ctrl+e", "workbench.action.quickOpen"),
        ("ctrl+,", "workbench.action.openSettings"),
    ];
    Value::Array(bort.iter().map(|(tast, kommando)| json!({ "key": tast, "command": format!("-{kommando}") })).collect())
}

/// Reglene til agentene: `hugr/regler/felles/` gjelder alle, og
/// `hugr/regler/<modus>/` gjelder én agent.
fn skriv_regler(app: &App, f: &Fasit) -> Result<()> {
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
            std::fs::copy(fil.path(), til.join(fil.file_name()))?;
        }
    }
    Ok(())
}

/// Skriver alt på nytt fra fasiten og innstillingene. Zoo Code leser
/// modellprofilene og modusene når vinduet lastes.
pub async fn skriv_alt(app: &App) -> Result<()> {
    let f = innstillinger::les_fasit(app)?;
    let i = innstillinger::les(app, &f);
    let modeller = innstillinger::modeller(app).await;
    let agent = {
        let mut t = app.t.lock().await;
        t.agent = gjeldende_agent(&f, &i, &t.agent);
        t.agent.clone()
    };

    std::fs::create_dir_all(arbeidsmappe(app))?;
    std::fs::create_dir_all(blogeditor_hjem(app).join("kommando"))?;
    skriv(&app.o.hjem.join("zoo-settings.json"), &serde_json::to_string_pretty(&zoo_innstillinger(app, &f, &i, &modeller, &agent))?, true)?;
    skriv(&app.o.hjem.join(".local/share/code-server/User/settings.json"), &serde_json::to_string_pretty(&bruker_innstillinger(app))?, false)?;
    skriv(&app.o.hjem.join(".local/share/code-server/User/keybindings.json"), &serde_json::to_string_pretty(&hurtigtaster())?, false)?;
    skriv_regler(app, &f)?;
    skriv_agent(app, &f, &agent)?;

    let innst = lager(app).join("settings");
    skriv(&innst.join("custom_modes.yaml"), &serde_json::to_string_pretty(&json!({ "customModes": moduser(&f) }))?, false)?;
    skriv(
        &innst.join("mcp_settings.json"),
        &serde_json::to_string_pretty(&json!({
            "mcpServers": {
                mcp::NAVN: {
                    "type": "streamable-http",
                    "url": format!("http://127.0.0.1:{}/mcp", app.o.port),
                    "alwaysAllow": mcp::verktoynavn(false),
                    "timeout": 300,
                    "disabled": false,
                },
                mcp::NAVN_LES: {
                    "type": "streamable-http",
                    "url": format!("http://127.0.0.1:{}/mcp/les", app.o.port),
                    "alwaysAllow": mcp::verktoynavn(true),
                    "timeout": 300,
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
    skriv(&blogeditor_hjem(app).join("agent.json"), &json!({ "modus": agent, "profil": trinn }).to_string(), false)
}

/// Bytter agenten neste samtale starter hos.
pub async fn sett_agent(app: &App, onsket: &str) -> Result<String> {
    let f = innstillinger::les_fasit(app)?;
    let i = innstillinger::les(app, &f);
    let agent = gjeldende_agent(&f, &i, onsket);
    app.t.lock().await.agent = agent.clone();
    skriv_agent(app, &f, &agent)?;
    app.lagre_tilstand().await;
    Ok(agent)
}

/// Blokken markøren står i, til knappene over skrivefeltet i samtalen.
/// Utvidelsen i code-server sender den videre til samtalen. Står
/// markøren i en tekstblokk, er knappen Tekst uthevet, og i et bilde
/// knappen Bilde. Da arbeider agenten med den blokken.
pub fn skriv_kontekst(app: &App, slag: Option<&str>, id: &str, om: &str) -> Result<()> {
    let slag = slag.filter(|s| ["tekst", "bilde"].contains(s));
    let id: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(40).collect();
    let om: String = om.chars().filter(|c| !c.is_control()).take(120).collect();
    let k = match slag {
        Some(s) if !id.is_empty() => json!({ "slag": s, "id": id, "om": om }),
        _ => json!({ "slag": null }),
    };
    skriv(&blogeditor_hjem(app).join("kontekst.json"), &k.to_string(), false)
}

/// Ber utvidelsen i code-server gjøre noe med Zoo Code, og venter på
/// svaret. `None` når ikke noe vindu er åpent: da er kommandoen fjernet
/// igjen, så den ikke utføres senere.
pub async fn kommando(app: &App, k: Value, vent: Duration) -> Option<Value> {
    let mappe = blogeditor_hjem(app).join("kommando");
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

// Blogeditor: holder det blanke UI-et, og utfører det stripen ber om.
//
// Arvet fra Cadifai (arbeidsflate/hugr/oppstart-extension), der alt
// under er prøvd mot Zoo Code 3.87. Her er det prøvd mot 3.98.3.
//
//   1. Samtalen med Zoo Code er hele flaten. Alt annet som åpner seg,
//      lukkes.
//   2. Tjeneren til Blogeditor legger kommandoer som filer i
//      ~/.blogeditor/kommando/. De utføres her, fordi bare en utvidelse
//      kan snakke med Zoo Code.
//   3. Hvilken samtale som står i ruten, meldes til tjeneren, som
//      tegner linjen over samtalen.
const vscode = require("vscode");
const fs = require("fs");
const path = require("path");

const HJEM = process.env.BLOGEDITOR_HJEM || "/home/coder/.blogeditor";
const KOMMANDO = path.join(HJEM, "kommando");
const VINDU = path.join(HJEM, "vindu");
const MEG = `${Date.now()}-${process.pid}`;

// --- Samtalen er hele flaten ---------------------------------------------
// Tittellinjen og lukkeknappene er skjult, så en fane som legger seg
// foran samtalen, kan ikke lukkes av brukeren. Vakten lukker hver fane
// som ikke er samtalen. En ulagret fane forkastes: vakten skriver aldri
// i Prosjektet.
//
// Diff-visningen til Zoo Code får stå i 30 sekunder. Den brukes ikke når
// «Background editing» er på, men er innstillingen borte, skal ikke
// vakten rive vekk en fil mens Zoo Code skriver i den.

const ZOO_DIFF = "cline-diff";
const DIFF_FRIST_MS = 30_000;
const BORTE_FRIST_MS = 4_000;

const alleFaner = () => vscode.window.tabGroups.all.flatMap((g) => g.tabs);
const erSamtale = (t) => t.input instanceof vscode.TabInputWebview;
const erZooDiff = (t) =>
  t.input instanceof vscode.TabInputTextDiff && t.input.original.scheme === ZOO_DIFF;

function filI(t) {
  if (t.input instanceof vscode.TabInputText) return t.input.uri;
  if (t.input instanceof vscode.TabInputTextDiff) return t.input.modified;
  return null;
}

let diffSett = 0;
let samtaleBorte = 0;
let rydder = false;

async function holdSamtalenFremme(straks = false) {
  if (rydder || !erNyesteVindu()) return false;
  const andre = alleFaner().filter((t) => !erSamtale(t));
  if (!straks && andre.some(erZooDiff)) {
    diffSett = diffSett || Date.now();
    if (Date.now() - diffSett < DIFF_FRIST_MS) return false;
  }
  diffSett = 0;
  // Samtalen åpnes først når den har vært borte en stund: Zoo Code
  // lukker selv fanen og åpner en ny når et oppdrag starter.
  const borte = !alleFaner().some(erSamtale);
  samtaleBorte = borte ? samtaleBorte || Date.now() : 0;
  const mangler = borte && (straks || Date.now() - samtaleBorte >= BORTE_FRIST_MS);
  if (andre.length === 0 && !mangler) return false;
  rydder = true;
  try {
    const ulagret = new Map();
    for (const t of andre) {
      const fil = filI(t);
      if (t.isDirty && fil) ulagret.set(fil.toString(), fil);
    }
    for (const fil of ulagret.values()) {
      try {
        await vscode.window.showTextDocument(fil, { preview: false, preserveFocus: false });
        await vscode.commands.executeCommand("workbench.action.revertAndCloseActiveEditor");
      } catch (_) {}
    }
    const igjen = alleFaner().filter((t) => !erSamtale(t) && !t.isDirty);
    if (igjen.length > 0) {
      try {
        await vscode.window.tabGroups.close(igjen, true);
      } catch (_) {}
    }
    if (mangler) await vscode.commands.executeCommand("zoo-code.openInNewTab");
  } finally {
    rydder = false;
  }
  return true;
}

async function ryddLayout() {
  // openInNewTab legger samtalen i en delt kolonne. Én editorgruppe
  // gjør den til hele flaten.
  for (const k of [
    "workbench.action.editorLayoutSingle",
    "workbench.action.closeSidebar",
    "workbench.action.closePanel",
    "workbench.action.closeAuxiliaryBar",
  ]) {
    try {
      await vscode.commands.executeCommand(k);
    } catch (_) {}
  }
}

function startFanevakt() {
  let venter = null;
  const snart = () => {
    clearTimeout(venter);
    venter = setTimeout(async () => {
      try {
        if (await holdSamtalenFremme()) await ryddLayout();
      } catch (_) {}
    }, 1000);
  };
  vscode.window.tabGroups.onDidChangeTabs(snart);
  setInterval(snart, 5_000);
}

// --- Kommandoer fra stripen ----------------------------------------------
//   { "kommando": "stopp" }       avbryt samtalen og vis en tom
//   { "kommando": "oppdrag", "tekst": "…", "modus": "…", "profil": "…" }
//                                 start en ny samtale
//   { "kommando": "tilstand" }    det som gjelder i Zoo Code nå
//   { "kommando": "aapne", "id": "…" }
//                                 vis en samtale fra historikken
//   { "kommando": "slett_samtale", "id": "…" }
//                                 slett en samtale og deloppgavene dens
//   { "kommando": "sett_inn", "tekst": "…" }
//                                 sett tekst inn i skrivefeltet, der markøren står
//
// Agenten neste samtale starter hos, står i ~/.blogeditor/agent.json
// ({ "modus": "…", "profil": "…" }). Se «Agenten» under.
// Svaret skrives i ~/.blogeditor/kommando/<navn>.svar, så tjeneren vet at
// kommandoen er utført.
//
// Bare det nyeste vinduet utfører kommandoer. code-server lar
// utvidelsene til et vindu som er lastet på nytt eller lukket, leve
// videre en stund, og de ser de samme filene. Prøvd 4.12.2026: et
// oppdrag som ble plukket opp av et slikt vindu, startet aldri. Hvert
// vindu skriver derfor navnet sitt i ~/.blogeditor/vindu når det starter,
// og det som ikke lenger står der, rører ingenting.

// Zoo Code svarer ikke alltid: et kall mot en flate som ikke er lastet,
// blir hengende. Uten en frist ville én slik kommando stoppet alle de
// neste, fordi de utføres én om gangen.
function medFrist(lofte, ms, hva) {
  let timer;
  const frist = new Promise((_, avvis) => {
    timer = setTimeout(() => avvis(new Error(`${hva} svarte ikke på ${Math.round(ms / 1000)} sekunder`)), ms);
  });
  return Promise.race([lofte, frist]).finally(() => clearTimeout(timer));
}

function erNyesteVindu() {
  try {
    return fs.readFileSync(VINDU, "utf8") === MEG;
  } catch (_) {
    return false;
  }
}

async function zooApi() {
  const ext = vscode.extensions.all.find((e) => /\.zoo-code$/i.test(e.id));
  if (!ext) return null;
  if (!ext.isActive) {
    try {
      await ext.activate();
    } catch (_) {
      return null;
    }
  }
  return ext.exports || null;
}

// Samtalen går i en fane, og fanen har sin egen tilstand. Det Zoo Code
// eksporterer, er sidestolpen. Fanen nås gjennom klassen til sidestolpen,
// som holder rede på alle flatene.
async function ruten() {
  const api = await zooApi();
  const side = api && api.sidebarProvider;
  if (!side) return null;
  const Klasse = side.constructor;
  try {
    const synlig = typeof Klasse.getVisibleInstance === "function" && Klasse.getVisibleInstance();
    if (synlig) return synlig;
  } catch (_) {}
  try {
    const alle = typeof Klasse.getAllInstances === "function" ? Klasse.getAllInstances() : [];
    return alle.find((p) => p !== side) || side;
  } catch (_) {
    return side;
  }
}

// --- Samtalen som står i ruten ----------------------------------------------
// Stripen tegner linjen over samtalen og må vite hvilken samtale det
// er. Id-en skrives i ~/.blogeditor/samtale.json når den endrer seg.
// «null» er en tom samtale.

const SAMTALE = path.join(HJEM, "samtale.json");
let samtaleMeldt;

async function meldSamtalen() {
  if (!erNyesteVindu()) return;
  const p = await ruten();
  if (!p || typeof p.getCurrentTask !== "function") return;
  let id = null;
  try {
    const oppgave = p.getCurrentTask();
    id = oppgave && oppgave.taskId ? oppgave.taskId : null;
  } catch (_) {
    return;
  }
  if (id === samtaleMeldt) return;
  try {
    fs.writeFileSync(SAMTALE + ".tmp", JSON.stringify({ id }));
    fs.renameSync(SAMTALE + ".tmp", SAMTALE);
    samtaleMeldt = id;
  } catch (_) {}
}

async function aapne(id) {
  const p = await ruten();
  if (!p || typeof p.showTaskWithId !== "function") return { ok: false, feil: "Zoo Code har ikke showTaskWithId" };
  try {
    await p.showTaskWithId(id);
  } catch (e) {
    return { ok: false, feil: `Zoo Code åpnet ikke samtalen: ${e && e.message ? e.message : e}` };
  }
  await meldSamtalen();
  return { ok: true };
}

async function slettSamtale(id) {
  const p = await ruten();
  if (!p || typeof p.deleteTaskWithId !== "function") return { ok: false, feil: "Zoo Code har ikke deleteTaskWithId" };
  try {
    // Deloppgavene går med.
    await p.deleteTaskWithId(id, true);
    if (typeof p.postStateToWebview === "function") await p.postStateToWebview();
  } catch (e) {
    return { ok: false, feil: `Zoo Code slettet ikke samtalen: ${e && e.message ? e.message : e}` };
  }
  await meldSamtalen();
  return { ok: true };
}

// Teksten settes inn der markøren står i skrivefeltet, og sendes ikke.
async function settInn(tekst) {
  const p = await ruten();
  if (!p || typeof p.postMessageToWebview !== "function") return { ok: false, feil: "Zoo Code har ikke noe skrivefelt å sette inn i" };
  await p.postMessageToWebview({ type: "insertTextIntoTextarea", text: tekst });
  try {
    await p.postMessageToWebview({ type: "action", action: "focusInput" });
  } catch (_) {}
  return { ok: true };
}

async function stopp() {
  // Samtalen går i en fane med egen tilstand, og funksjonen Zoo Code
  // eksporterer (cancelCurrentTask) ser bare sidestolpen. Kommandoen
  // bak «Ny samtale» gjelder fanen som vises: den avbryter oppgaven
  // der og viser en tom samtale.
  await vscode.commands.executeCommand("zoo-code.plusButtonClicked");
  const api = await zooApi();
  if (api && api.cancelCurrentTask) {
    try {
      await api.cancelCurrentTask();
    } catch (_) {}
  }
  // Avbruddet skriver de siste meldingene. Etterpå settes agenten
  // tilbake: en deloppgave som ble avbrutt, etterlater modusen sin.
  await new Promise((r) => setTimeout(r, 800));
  await holdAgenten(true);
  await meldSamtalen();
  return { ok: true };
}

// --- Agenten ---------------------------------------------------------------
// Modusen og modellprofilen er felles for hele editoren i Zoo Code. En
// deloppgave bytter modus, og blir den avbrutt, starter neste samtale i
// deloppgavens modus. Agenten Jørn har valgt, settes derfor tilbake:
// når vinduet starter, når fila endres, og etter «stopp».
//
//   handleModeSwitch(modus, null) bytter modusen for det som starter
//     heretter. Den er ikke i det eksporterte API-et og hentes fra
//     sidestolpen.
//   setActiveProfile(navn) binder modellprofilen til modusen som
//     gjelder, og kommer derfor etterpå.
//
// Modusen byttes aldri mens en samtale går: bare når den siste meldingen
// i den nyeste samtalen er at den er ferdig, eller når det er bedt om
// (tving).

const AGENT = path.join(HJEM, "agent.json");
let agentLest = "";

async function settAgent(modus, profil) {
  const api = await zooApi();
  const provider = api && api.sidebarProvider;
  if (!provider || typeof provider.handleModeSwitch !== "function") {
    return { ok: false, feil: "Zoo Code har ikke handleModeSwitch" };
  }
  await provider.handleModeSwitch(modus, null);
  if (profil && typeof api.setActiveProfile === "function") await api.setActiveProfile(profil);
  return { ok: true };
}

function samtalenErFerdig() {
  let lager = "";
  try {
    lager = vscode.workspace.getConfiguration("zoo-code").get("customStoragePath", "");
  } catch (_) {}
  if (!lager) return false;
  let nyest = { tid: 0, sti: null };
  try {
    for (const id of fs.readdirSync(path.join(lager, "tasks"))) {
      try {
        const sti = path.join(lager, "tasks", id, "ui_messages.json");
        const tid = fs.statSync(sti).mtimeMs;
        if (tid > nyest.tid) nyest = { tid, sti };
      } catch (_) {}
    }
  } catch (_) {
    return true; // ingen samtaler ennå
  }
  if (!nyest.sti) return true;
  try {
    const meldinger = JSON.parse(fs.readFileSync(nyest.sti, "utf8"));
    const siste = meldinger[meldinger.length - 1];
    return !!siste && siste.type === "ask" && ["completion_result", "resume_completed_task"].includes(siste.ask);
  } catch (_) {
    return false;
  }
}

async function holdAgenten(tving = false) {
  if (!erNyesteVindu()) return;
  let tekst;
  try {
    tekst = fs.readFileSync(AGENT, "utf8");
  } catch (_) {
    return;
  }
  const api = await zooApi();
  if (!api) return;
  let naa = "";
  try {
    naa = api.getConfiguration().mode;
  } catch (_) {}
  let a;
  try {
    a = JSON.parse(tekst);
  } catch (_) {
    return;
  }
  // Fila er ny (Jørn har valgt agent), eller modusen er en annen enn
  // den valgte og ingenting går.
  const ny = tekst !== agentLest;
  if (!tving && !ny && (naa === a.modus || !samtalenErFerdig())) return;
  const svar = await settAgent(a.modus, a.profil);
  if (svar.ok) agentLest = tekst;
}

// --- Innstillingene ----------------------------------------------------------
// Tjeneren skriver modellene, sikkerhetsvakten og takene i fila
// «zoo-code.autoImportSettingsPath» peker på. Zoo Code leser den bare
// når utvidelsene starter, og code-server lar dem leve videre gjennom
// omlastinger. Prøvd 4.12.2026: et tak som ble satt til 1 i
// Innstillinger, gjaldt ikke for neste samtale. Fila følges derfor
// her, og endringene legges inn i Zoo Code når den er skrevet på nytt.
//
//   upsertProfile(navn, profil, false) lagrer modellprofilen uten å
//     bytte til den.
//   contextProxy.setValues(…) er det setConfiguration i Zoo Code gjør
//     med de felles innstillingene. setConfiguration selv brukes ikke:
//     den lagrer også alt den får, som en modellprofil.
//
// Profilen en samtale bruker, lastes når agenten settes. Den settes
// derfor på nytt etterpå, men aldri mens en samtale går.

let innstillingerBrukt = 0;
let agentVenter = false;

async function brukInnstillinger() {
  if (!erNyesteVindu()) return;
  if (agentVenter && samtalenErFerdig()) {
    agentVenter = false;
    await holdAgenten(true);
  }
  let sti = "";
  try {
    sti = vscode.workspace.getConfiguration("zoo-code").get("autoImportSettingsPath", "");
  } catch (_) {}
  if (!sti) return;
  let tid;
  try {
    tid = fs.statSync(sti).mtimeMs;
  } catch (_) {
    return;
  }
  if (tid === innstillingerBrukt) return;
  const api = await zooApi();
  const provider = api && api.sidebarProvider;
  if (!provider || !provider.contextProxy || typeof provider.contextProxy.setValues !== "function") return;
  let d;
  try {
    d = JSON.parse(fs.readFileSync(sti, "utf8"));
  } catch (_) {
    return; // halvskrevet, prøves igjen i neste runde
  }
  const profiler = (d.providerProfiles && d.providerProfiles.apiConfigs) || {};
  if (typeof api.upsertProfile === "function") {
    for (const [navn, profil] of Object.entries(profiler)) await api.upsertProfile(navn, profil, false);
  }
  // En profil tjeneren ikke lager lenger (trinnene før de ble ett per
  // agent), slettes. En samtale som viser til den, får profilen til
  // agenten sin når den åpnes.
  const psm = provider.providerSettingsManager;
  if (psm && typeof psm.listConfig === "function" && typeof api.deleteProfile === "function") {
    try {
      for (const p of await psm.listConfig()) {
        if (String(p.id || "").startsWith("blogeditor-") && !(p.name in profiler)) await api.deleteProfile(p.name).catch(() => {});
      }
    } catch (_) {}
  }
  // Modusene følger Prosjektet (custom_modes.yaml), og modusen og
  // profilen som gjelder, settes av «Agenten» over.
  const { customModes, mode, lastShownAnnouncementId, ...felles } = d.globalSettings || {};
  await provider.contextProxy.setValues(felles);
  if (typeof provider.postStateToWebview === "function") await provider.postStateToWebview();
  innstillingerBrukt = tid;
  agentVenter = true;
}

// Det som gjelder i Zoo Code nå. Tjeneren og prøvene leser det for å
// se at innstillingene er kommet fram.
async function tilstand() {
  const api = await zooApi();
  if (!api) return { ok: false, feil: "Zoo Code svarer ikke" };
  const c = api.getConfiguration();
  let profiler;
  try {
    const psm = api.sidebarProvider && api.sidebarProvider.providerSettingsManager;
    if (psm && typeof psm.listConfig === "function") profiler = (await psm.listConfig()).map((p) => p.name);
  } catch (_) {}
  return {
    ok: true,
    profiler,
    modus: c.mode,
    profil: c.currentApiConfigName,
    modell: c.openAiModelId,
    tenkenivaa: c.reasoningEffort,
    tak_kall: c.allowedMaxRequests,
    tak_kostnad: c.allowedMaxCost,
  };
}

async function oppdrag(tekst, modus, profil) {
  const api = await zooApi();
  if (!api || !api.startNewTask) return { ok: false, feil: "Zoo Code har ikke startNewTask" };
  const configuration = {};
  if (modus) configuration.mode = modus;
  if (profil) configuration.currentApiConfigName = profil;
  // newTab: Zoo Code lukker fanene og åpner oppgaven som egen fane.
  const id = await api.startNewTask({ configuration, text: tekst, newTab: true });
  await new Promise((r) => setTimeout(r, 1000));
  await ryddLayout();
  return { ok: true, id };
}

// --- Blokken markøren står i -------------------------------------------------
// Editoren melder den til tjeneren, som skriver ~/.blogeditor/kontekst.json.
// Knappene over skrivefeltet (hugr/blankt-ui.py) får den her, som en
// melding til samtalen, sammen med agenten samtalen i ruten er hos:
// Tekst eller Bilde velges, og agenten arbeider med blokken. Sendes når fila endres, og ellers hvert tredje sekund, så
// en samtale som er lastet på nytt, også får den.

const KONTEKST = path.join(HJEM, "kontekst.json");
let kontekstSendt = { tekst: "", tid: 0 };

async function sendKontekst() {
  let tekst;
  try {
    tekst = fs.readFileSync(KONTEKST, "utf8");
  } catch (_) {
    tekst = '{"slag":null}';
  }
  // Agenten samtalen i ruten er hos: Enter svarer i den samtalen bare
  // når den er hos den valgte agenten.
  let samtale = null;
  try {
    const p = await ruten();
    const oppgave = p && typeof p.getCurrentTask === "function" ? p.getCurrentTask() : null;
    samtale = (oppgave && (oppgave._taskMode || oppgave.taskMode)) || null;
  } catch (_) {}
  const nokkel = tekst + "|" + samtale;
  if (nokkel === kontekstSendt.tekst && Date.now() - kontekstSendt.tid < 3000) return;
  let kontekst;
  try {
    kontekst = JSON.parse(tekst);
  } catch (_) {
    return;
  }
  const api = await zooApi();
  const side = api && api.sidebarProvider;
  const Klasse = side && side.constructor;
  let flater = [];
  try {
    flater = Klasse && typeof Klasse.getAllInstances === "function" ? Klasse.getAllInstances() : [side];
  } catch (_) {
    flater = [side];
  }
  for (const p of flater) {
    if (!p || typeof p.postMessageToWebview !== "function") continue;
    try {
      await p.postMessageToWebview({ type: "blogeditorKontekst", kontekst, samtale });
    } catch (_) {}
  }
  kontekstSendt = { tekst: nokkel, tid: Date.now() };
}

async function utfor(k) {
  if (k.kommando === "stopp") return stopp();
  if (k.kommando === "tilstand") return tilstand();
  if (k.kommando === "aapne" && typeof k.id === "string") return aapne(k.id);
  if (k.kommando === "slett_samtale" && typeof k.id === "string") return slettSamtale(k.id);
  if (k.kommando === "sett_inn" && typeof k.tekst === "string" && k.tekst) return settInn(k.tekst);
  if (k.kommando === "oppdrag" && typeof k.tekst === "string" && k.tekst.trim()) {
    return oppdrag(k.tekst, k.modus, k.profil);
  }
  return { ok: false, feil: "ukjent kommando" };
}

// Tjeneren venter opptil 28 sekunder på svaret (hugr::kommando).
const KOMMANDO_FRIST_MS = 20_000;

function startKommandovakt() {
  let opptatt = false;
  let runde = 0;
  setInterval(async () => {
    if (opptatt || !erNyesteVindu()) return;
    opptatt = true;
    try {
      let navn = [];
      try {
        navn = fs.readdirSync(KOMMANDO).filter((n) => n.endsWith(".json")).sort();
      } catch (_) {}
      for (const n of navn) {
        const sti = path.join(KOMMANDO, n);
        let k;
        try {
          k = JSON.parse(fs.readFileSync(sti, "utf8"));
          fs.unlinkSync(sti);
        } catch (e) {
          // Halvskrevet fil prøves igjen. En som har ligget lenge, ryddes.
          try {
            if (Date.now() - fs.statSync(sti).mtimeMs < 10_000) continue;
            fs.unlinkSync(sti);
          } catch (_) {}
          k = null;
        }
        let svar;
        try {
          svar = k ? await medFrist(utfor(k), KOMMANDO_FRIST_MS, "Zoo Code") : { ok: false, feil: "kommandoen lot seg ikke lese" };
        } catch (e) {
          svar = { ok: false, feil: String(e && e.message ? e.message : e) };
        }
        try {
          fs.writeFileSync(sti.replace(/\.json$/, ".svar"), JSON.stringify(svar));
        } catch (_) {}
      }
      runde += 1;
      // Det som gjøres i ro og mak, får heller ikke stoppe kommandoene.
      if (runde % 5 === 0) await medFrist(holdAgenten(), KOMMANDO_FRIST_MS, "Zoo Code");
      if (runde % 5 === 2) await medFrist(brukInnstillinger(), KOMMANDO_FRIST_MS, "Zoo Code");
      if (runde % 3 === 1) await medFrist(meldSamtalen(), KOMMANDO_FRIST_MS, "Zoo Code");
      await medFrist(sendKontekst(), KOMMANDO_FRIST_MS, "Zoo Code");
    } catch (_) {
      /* prøves igjen i neste runde */
    } finally {
      opptatt = false;
    }
  }, 300);
}

function activate() {
  const start = async () => {
    try {
      await holdSamtalenFremme(true);
      await ryddLayout();
    } catch (_) {
      /* samtalen får heller åpnes for hånd enn at oppstarten feiler */
    }
  };
  setTimeout(start, 1500);
  setTimeout(start, 5000); // andre runde når alt er lastet
  setTimeout(startFanevakt, 6000);
  try {
    fs.mkdirSync(KOMMANDO, { recursive: true });
    fs.writeFileSync(VINDU, MEG);
  } catch (_) {}
  startKommandovakt();
}

function deactivate() {}

module.exports = { activate, deactivate };

#!/usr/bin/env python3
"""Det blanke UI-et: Jørn ser chatten til Zoo Code og ingenting annet.

Kjøres én gang, når imaget bygges. Hver endring må treffe: treffer den
ikke, feiler bygget med navnet på endringen. Da er Zoo Code eller
code-server oppgradert, og endringen må ses over på nytt.

Arvet fra Cadifai (arbeidsflate/hugr/entrypoint.sh), der det samme
gjøres ved hver oppstart og uten at en bom merkes. Tekstene og
velgerne er kontrollert mot Zoo Code 3.98.3 og code-server 4.140.0.

Bruk: blankt-ui.py <mappen til Zoo Code-utvidelsen> <workbench.html> <ut.json> <agenter.json>

I <ut.json> skrives det tjeneren trenger å vite om denne utgaven av Zoo
Code: id-en til kunngjøringen, som ellers dekker flaten ved første
start.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

MERKE = "BLOGEDITOR-BLANKT-UI"

# code-server: tittellinjen og varslene skjules. Raden over samtalen
# er slått av med en innstilling (showTabs), og vises bare sammen med
# filene. Da har den ingen knapper.
WORKBENCH_CSS = f"""<style>/* {MERKE} */
.monaco-workbench .part.titlebar {{ opacity: 0 !important; pointer-events: none !important; }}
.monaco-workbench .notifications-toasts {{ display: none !important; }}
.monaco-workbench .part.panel {{ display: none !important; }}
.monaco-workbench .part.editor .title .tab .tab-actions {{ display: none !important; }}
.monaco-workbench .part.editor .title-actions .codicon-split-horizontal,
.monaco-workbench .part.editor .title-actions .codicon-close,
.monaco-workbench .part.editor .title-actions .codicon-toolbar-more {{ display: none !important; }}
</style>"""

# Zoo Code: det som ikke kan slås av med innstillinger.
ZOO_CSS = f"""
/* {MERKE} */
/* Introblokken beholder plassen sin, så promptfeltet står nederst. */
div.flex.flex-col.h-full.p-6.min-h-0.overflow-y-auto.gap-4.relative {{ visibility: hidden !important; }}
/* Linjen med modus, modellprofil og automatisk godkjenning. Agenten
   velges med knappene over skrivefeltet. */
div:has(> [data-testid="mode-selector-root"]),
div:has(> div > [data-testid="mode-selector-root"]),
div:has(> div > [data-testid="mode-selector-trigger"]) {{ display: none !important; }}
/* Bildeknappen åpner fildialogen til VS Code, som ikke kan lukkes i
   det blanke UI-et. */
button[aria-label="Add images to message"],
div.z-30.flex.flex-col.items-center.gap-0 {{ display: none !important; }}
/* Sjekkpunktmenyen: sjekkpunkter er slått av. */
[data-testid="checkpoint-menu-container"] {{ display: none !important; }}
/* En synlig ramme rundt promptfeltet. */
div:has(> [data-testid="highlight-layer"]) {{
  border: 1px solid var(--vscode-focusBorder) !important;
  border-radius: 4px;
}}
/* Knappene for agentene over skrivefeltet (AGENT_JS under). */
#blogeditor-agenter {{ padding: 6px 0 4px; }}
#blogeditor-agenter .knapper {{ display: flex; gap: 6px; }}
#blogeditor-agenter .om {{
  padding: 4px 4px 0; font-size: 11px; color: var(--vscode-descriptionForeground);
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}}
#blogeditor-agenter .om:empty {{ display: none; }}
#blogeditor-agenter button {{
  flex: 1; min-width: 0; padding: 5px 4px; border-radius: 999px; cursor: pointer;
  font: 600 11px/1.2 var(--vscode-font-family); letter-spacing: 0.4px;
  color: var(--vscode-button-secondaryForeground); background: var(--vscode-button-secondaryBackground);
  border: 2px solid transparent; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}}
#blogeditor-agenter button:hover {{ background: var(--vscode-button-secondaryHoverBackground); }}
#blogeditor-agenter button.valgt {{ border-color: var(--vscode-button-background); }}
#blogeditor-agenter.blink button {{ animation: blogeditor-blink 0.5s ease-in-out 2; }}
@keyframes blogeditor-blink {{ 50% {{ background: var(--vscode-button-background); color: var(--vscode-button-foreground); }} }}
"""

# Agentknappene: én knapp per agent over skrivefeltet. Én agent er valgt
# (rammen), og Enter sender til den. Den velges med et trykk, eller av
# blokken skribenten sist valgte i innlegget: tekst velger Tekst, og et
# bilde Bilde. Et trykk med tekst i feltet sender teksten til den
# agenten, og et trykk på et tomt felt velger den bare (Jørn 24.12.2026).
# Er samtalen i ruten hos den valgte, svarer Enter i den samtalen. Ellers
# starter en ny samtale hos den valgte: meldingen «newTask» med modusen
# og modellprofilen, som Zoo Code bruker selv. «Start New Task» skjules:
# knappene gjør det samme.
#
# acquireVsCodeApi kan bare kalles én gang. Det første som kjøres i
# bygget, gjør at kallet gir det samme svaret hver gang, så knappene
# kan sende med det samme API-et som Zoo Code.
#
# Blokken og agenten samtalen i ruten er hos, kommer fra utvidelsen
# (meldingen «blogeditorKontekst»). Linjen under knappene sier hva den
# valgte agenten arbeider med: blokken (Tekst og Bilde), eller hele
# innlegget.
AGENT_JS_FORAN = "(()=>{const a=globalThis.acquireVsCodeApi;if(typeof a===\"function\"){let v;globalThis.acquireVsCodeApi=()=>v||(v=a())}})();\n"

AGENT_JS = r"""
;(() => {
  const AGENTER = __AGENTER__;
  const INTRO = "div.flex.flex-col.h-full.p-6.min-h-0.overflow-y-auto.gap-4.relative";
  // Blokken skribenten sist valgte i innlegget, og agenten samtalen i
  // ruten er hos. Begge kommer fra utvidelsen.
  let kontekst = { slag: null };
  let sistKontekst = "";
  let samtale = null;
  // Den valgte agenten: den med rammen, som Enter sender til.
  let valgt = null;
  const agent = (modus) => AGENTER.find((a) => a.modus === modus) || null;
  const api = () => (typeof acquireVsCodeApi === "function" ? acquireVsCodeApi() : null);
  const felt = () => document.querySelector(".chat-text-area textarea");
  const tom = () => !!document.querySelector(INTRO);
  function settVerdi(ta, verdi) {
    const sett = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value").set;
    sett.call(ta, verdi);
    ta.dispatchEvent(new Event("input", { bubbles: true }));
  }
  function blink() {
    const r = document.getElementById("blogeditor-agenter");
    if (!r) return;
    r.classList.remove("blink");
    void r.offsetWidth;
    r.classList.add("blink");
  }
  // Blokken gjelder Tekst og Bilde, når den er av deres slag.
  const blokkFor = (a) => !!a && !!kontekst.slag && kontekst.slag === a.modus && !!kontekst.id;
  function start(a, tekst) {
    let oppdrag = tekst;
    if (blokkFor(a)) {
      oppdrag += kontekst.id === "tittel"
        ? "\n\nGjelder blokken [tittel] (tittelen på innlegget), som skribenten valgte i innlegget. Arbeid med tittelen, ikke med resten av innlegget."
        : "\n\nGjelder blokken [" + kontekst.id + "]" + (kontekst.om ? " (" + kontekst.om + ")" : "") + ", som skribenten valgte i innlegget. Arbeid med den blokken, ikke med resten av innlegget.";
    }
    const v = api();
    if (!v) return;
    const ta = felt();
    settVerdi(ta, "");
    samtale = a.modus;
    const ny = () => v.postMessage({ type: "newTask", text: oppdrag, images: [], taskConfiguration: { mode: a.modus, currentApiConfigName: a.profil } });
    if (tom()) return ny();
    // Zoo Code bytter profilen før den lukker samtalen i ruten, og den
    // samtalen får da den nye profilen. Lukk den først.
    v.postMessage({ type: "clearTask" });
    const slutt = Date.now() + 5000;
    const vent = () => (tom() || Date.now() > slutt ? ny() : setTimeout(vent, 50));
    vent();
  }
  // Et trykk på en agent: med tekst i feltet går den dit, og uten tekst
  // blir agenten bare valgt.
  function trykk(a) {
    valgt = a.modus;
    oppdater();
    const ta = felt();
    const tekst = ta ? ta.value.trim() : "";
    if (tekst) start(a, tekst);
    else if (ta) ta.focus();
  }
  // Enter og send-knappen: til den valgte agenten. Er samtalen i ruten
  // hos den, svarer Zoo Code som vanlig i samtalen. Ellers starter en
  // ny samtale hos den valgte. Svarer true når Zoo Code skal sende selv.
  function sendValgt() {
    const a = agent(valgt);
    if (!a) {
      blink();
      return false;
    }
    if (!tom() && samtale === a.modus) return true;
    const ta = felt();
    const tekst = ta ? ta.value.trim() : "";
    if (!tekst) return false;
    start(a, tekst);
    return false;
  }
  function oppdater() {
    const r = document.getElementById("blogeditor-agenter");
    if (!r) return;
    for (const k of r.querySelectorAll("button")) {
      const a = agent(k.dataset.modus);
      const her = a.modus === valgt;
      k.classList.toggle("valgt", her);
      k.title = a.gjor + (her ? "\n\nValgt: Enter sender hit." : "\n\nTrykk for å velge. Med tekst i feltet sendes den hit.");
    }
    const a = agent(valgt);
    const om = !a ? "Velg agent" : blokkFor(a) ? a.navn + ": " + (kontekst.om || "blokken du valgte") : a.navn + ": hele innlegget";
    const linje = r.querySelector(".om");
    if (linje.textContent !== om) {
      linje.textContent = om;
      linje.title = blokkFor(a) ? om + ". Klikk et annet sted i innlegget for å bytte." : "";
    }
  }
  function sikre() {
    for (const b of document.querySelectorAll("button")) {
      if (b.textContent.trim() === "Start New Task" && b.style.display !== "none") b.style.display = "none";
    }
    const ta = felt();
    const linje = ta && ta.closest(".chat-text-area") && ta.closest(".chat-text-area").parentElement && ta.closest(".chat-text-area").parentElement.parentElement;
    if (!linje || linje.querySelector("#blogeditor-agenter")) return;
    const r = document.createElement("div");
    r.id = "blogeditor-agenter";
    r.setAttribute("data-test", "agentknapper");
    const knapper = document.createElement("div");
    knapper.className = "knapper";
    const om = document.createElement("div");
    om.className = "om";
    om.setAttribute("data-test", "agentkontekst");
    r.append(knapper, om);
    for (const a of AGENTER) {
      const k = document.createElement("button");
      k.type = "button";
      k.textContent = a.navn;
      k.dataset.modus = a.modus;
      k.setAttribute("data-test", "agent-" + a.modus);
      k.addEventListener("mousedown", (e) => e.preventDefault());
      k.addEventListener("click", () => trykk(a));
      knapper.appendChild(k);
    }
    linje.insertBefore(r, linje.firstChild);
    oppdater();
  }
  document.addEventListener("keydown", (e) => {
    if (e.key !== "Enter" || e.shiftKey || e.isComposing) return;
    if (!(e.target instanceof HTMLTextAreaElement) || !e.target.closest(".chat-text-area")) return;
    if (sendValgt()) return;
    e.preventDefault();
    e.stopImmediatePropagation();
  }, true);
  document.addEventListener("click", (e) => {
    const b = e.target instanceof Element ? e.target.closest("button[aria-label]") : null;
    if (!b || !/^Press .* to send$/.test(b.getAttribute("aria-label"))) return;
    if (sendValgt()) return;
    e.preventDefault();
    e.stopImmediatePropagation();
  }, true);
  window.addEventListener("message", (e) => {
    if (!e.data || e.data.type !== "blogeditorKontekst") return;
    samtale = e.data.samtale || null;
    if (!e.data.kontekst) return;
    kontekst = e.data.kontekst;
    // En ny blokk i innlegget velger agenten for den. Den samme blokken
    // meldes på nytt hvert tredje sekund, og overstyrer ikke et trykk.
    const naa = JSON.stringify(kontekst);
    if (naa !== sistKontekst) {
      sistKontekst = naa;
      if (agent(kontekst.slag)) valgt = kontekst.slag;
    }
    oppdater();
  });
  new MutationObserver(sikre).observe(document.documentElement, { childList: true, subtree: true });
  sikre();
})();
"""

# Det CSS-en over må finne i bygget til Zoo Code.
ZOO_KREVER = [
    "flex flex-col h-full p-6 min-h-0 overflow-y-auto gap-4 relative",
    "mode-selector-root",
    "mode-selector-trigger",
    "Add images to message",
    "z-30 flex flex-col items-center gap-0",
    "checkpoint-menu-container",
    "highlight-layer",
    # Agentknappene
    "chat-text-area",
    "Start New Task",
    "to send",
]

feil: list[str] = []


def bytt(tekst: str, navn: str, monster: str, nytt: str, regex: bool = False) -> str:
    """Bytter nøyaktig ett sted, og noterer en bom."""
    ut, antall = re.subn(monster, nytt, tekst) if regex else (tekst.replace(monster, nytt), tekst.count(monster))
    if antall != 1:
        feil.append(f"{navn}: ventet ett treff, fant {antall}")
        return tekst
    return ut


def workbench(sti: Path) -> None:
    t = sti.read_text(encoding="utf-8")
    if MERKE in t:
        return
    sti.write_text(bytt(t, "workbench.html", "</head>", WORKBENCH_CSS + "</head>"), encoding="utf-8")


def zoo_css(sti: Path) -> None:
    t = sti.read_text(encoding="utf-8")
    if MERKE not in t:
        sti.write_text(t + ZOO_CSS, encoding="utf-8")


def agentknapper(agenter: Path) -> str:
    f = json.loads(agenter.read_text(encoding="utf-8"))
    liste = [{"modus": a["modus"], "navn": a["navn"], "profil": a["trinn"], "gjor": a["gjor"]} for a in f["agenter"]]
    if not liste:
        feil.append("agenter.json: ingen agenter")
    return AGENT_JS.replace("__AGENTER__", json.dumps(liste, ensure_ascii=False))


def zoo_js(sti: Path, knapper: str) -> None:
    t = sti.read_text(encoding="utf-8")
    for krav in ZOO_KREVER:
        if krav not in t:
            feil.append(f"index.js: fant ikke «{krav}», som CSS-en peker på")
    if MERKE in t:
        return
    # Norsk i promptfeltet (norm «språk»), uten hintet om @ og /.
    t = bytt(t, "hint", r"=`\\n\(\$\{\w+\(`chat:addContext`\)\}[^;]*?\}\)`", "=``", regex=True)
    t = bytt(t, "placeholder oppgave", "`Type your task here...`", "`Skriv oppdraget, og trykk Enter eller en annen agent \u2026`")
    t = bytt(t, "placeholder melding", "`Type a message...`", "`Skriv en melding \u2026`")
    # Promptfeltet: fire rader i ro, vokser til 16.
    t = bytt(t, "rader", "minRows:3,maxRows:15", "minRows:4,maxRows:16")
    sti.write_text(AGENT_JS_FORAN + t + knapper + f"\n/* {MERKE} */\n", encoding="utf-8")


def zoo_pakke(sti: Path) -> None:
    """Raden over samtalen i editoren har ingen knapper. Ny samtale,
    historikk og «Last opp fil» står i linjen Blogeditor tegner over
    samtalen. Innstillinger, markedsplass og eget vindu er tatt ut:
    innstillingene eies av Blogeditor."""
    p = json.loads(sti.read_text(encoding="utf-8"))
    if not p["contributes"]["menus"].get("editor/title"):
        feil.append("package.json: fant ingen knapper i editor/title")
    p["contributes"]["menus"]["editor/title"] = []
    sti.write_text(json.dumps(p, ensure_ascii=False, indent=2), encoding="utf-8")


def kunngjoring(zoo: Path) -> str:
    t = (zoo / "dist/extension.js").read_text(encoding="utf-8", errors="replace")
    # Agentknappene starter en samtale med modus og profil.
    if 'case"newTask"' not in t or "taskConfiguration)" not in t:
        feil.append("extension.js: «newTask» tar ikke imot taskConfiguration")
    treff = re.search(r'latestAnnouncementId\s*=\s*"([^"]+)"', t)
    if not treff:
        feil.append("extension.js: fant ikke latestAnnouncementId")
        return ""
    return treff.group(1)


def hoved(argv: list[str]) -> int:
    if len(argv) != 5:
        print(__doc__, file=sys.stderr)
        return 2
    zoo, wb = Path(argv[1]), Path(argv[2])
    Path(argv[3]).write_text(json.dumps({"kunngjoring": kunngjoring(zoo)}) + "\n", encoding="utf-8")
    workbench(wb)
    zoo_css(zoo / "webview-ui/build/assets/index.css")
    zoo_js(zoo / "webview-ui/build/assets/index.js", agentknapper(Path(argv[4])))
    zoo_pakke(zoo / "package.json")
    for f in feil:
        print(f"blankt-ui: {f}", file=sys.stderr)
    return 1 if feil else 0


if __name__ == "__main__":
    sys.exit(hoved(sys.argv))

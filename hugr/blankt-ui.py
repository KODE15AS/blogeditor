#!/usr/bin/env python3
"""Det blanke UI-et: Jørn ser chatten til Zoo Code og ingenting annet.

Kjøres én gang, når imaget bygges. Hver endring må treffe: treffer den
ikke, feiler bygget med navnet på endringen. Da er Zoo Code eller
code-server oppgradert, og endringen må ses over på nytt.

Arvet fra Cadifai (arbeidsflate/hugr/entrypoint.sh), der det samme
gjøres ved hver oppstart og uten at en bom merkes. Tekstene og
velgerne er kontrollert mot Zoo Code 3.98.3 og code-server 4.140.0.

Bruk: blankt-ui.py <mappen til Zoo Code-utvidelsen> <workbench.html> <ut.json>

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
   velges i stripen til Blogeditor. */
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


def zoo_js(sti: Path) -> None:
    t = sti.read_text(encoding="utf-8")
    for krav in ZOO_KREVER:
        if krav not in t:
            feil.append(f"index.js: fant ikke «{krav}», som CSS-en peker på")
    if MERKE in t:
        return
    # Norsk i promptfeltet (norm «språk»), uten hintet om @ og /.
    t = bytt(t, "hint", r"=`\\n\(\$\{\w+\(`chat:addContext`\)\}[^;]*?\}\)`", "=``", regex=True)
    t = bytt(t, "placeholder oppgave", "`Type your task here...`", "`Skriv hva du vil ha hjelp til \u2026`")
    t = bytt(t, "placeholder melding", "`Type a message...`", "`Skriv en melding \u2026`")
    # Promptfeltet: fire rader i ro, vokser til 16.
    t = bytt(t, "rader", "minRows:3,maxRows:15", "minRows:4,maxRows:16")
    sti.write_text(t + f"\n/* {MERKE} */\n", encoding="utf-8")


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
    treff = re.search(r'latestAnnouncementId\s*=\s*"([^"]+)"', t)
    if not treff:
        feil.append("extension.js: fant ikke latestAnnouncementId")
        return ""
    return treff.group(1)


def hoved(argv: list[str]) -> int:
    if len(argv) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    zoo, wb = Path(argv[1]), Path(argv[2])
    Path(argv[3]).write_text(json.dumps({"kunngjoring": kunngjoring(zoo)}) + "\n", encoding="utf-8")
    workbench(wb)
    zoo_css(zoo / "webview-ui/build/assets/index.css")
    zoo_js(zoo / "webview-ui/build/assets/index.js")
    zoo_pakke(zoo / "package.json")
    for f in feil:
        print(f"blankt-ui: {f}", file=sys.stderr)
    return 1 if feil else 0


if __name__ == "__main__":
    sys.exit(hoved(sys.argv))

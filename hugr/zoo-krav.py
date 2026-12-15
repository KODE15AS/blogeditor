#!/usr/bin/env python3
"""Det Ravnkodr trenger av Zoo Code, kontrollert mot utgaven i imaget.

Ravnkodr styrer Zoo Code gjennom innstillinger, kommandoer og
funksjoner som Zoo Code ikke lover å beholde. Denne fila er lista over
dem. Den kjøres når imaget bygges, og bygget feiler med navnet på det
som mangler. Da er Zoo Code oppgradert, og tilpasningen som trenger
det, må ses over: `docs/erfaringsoverforing.md` sier hva hver av dem er
til, og hvordan den prøves.

Kontrollen ser bare at navnet finnes i koden til Zoo Code. At det
virker som før, viser prøvene i `docs/erfaringsoverforing.md`.

Bruk: zoo-krav.py <mappen til Zoo Code-utvidelsen>
"""

from __future__ import annotations

import sys
from pathlib import Path

# (fil i utvidelsen, det som må finnes, hvem i Ravnkodr som trenger det)
EXT = "dist/extension.js"
PAKKE = "package.json"

KRAV: list[tuple[str, list[str], str]] = [
    # --- Innstillingene tjeneren skriver (tjener/src/hugr.rs) ---------
    (EXT, ["autoApprovalEnabled", "alwaysAllowReadOnly", "alwaysAllowReadOnlyOutsideWorkspace", "alwaysAllowWrite",
           "alwaysAllowWriteOutsideWorkspace", "alwaysAllowWriteProtected", "alwaysAllowExecute", "alwaysAllowMcp",
           "alwaysAllowSubtasks", "alwaysAllowModeSwitch", "alwaysAllowFollowupQuestions"],
     "E3 Full tilgang uten spørsmål (hugr.rs, zoo_innstillinger)"),
    (EXT, ["destructiveCommandGuardEnabled", "alwaysDenyUnapprovedCommands", "allowedCommands", "deniedCommands"],
     "E4 Sikkerhetsvakten og sperren i terminalen (hugr.rs)"),
    # Med vakten på spør Zoo Code bare dcg og leser ikke deniedCommands.
    # Sperren i drift ligger derfor også i oppsettet til dcg. At dcg
    # faktisk sperrer, prøves mot den kjørende containeren: test/sperre.sh.
    (EXT, ["ensureDcgInstalled", "runDcg", "dcgDecision", "dcgRuleId"],
     "E4 Vakten er dcg, og sperren i drift ligger i oppsettet dens (hugr/dcg/i-drift.toml)"),
    (EXT, ["allowedMaxRequests", "allowedMaxCost"], "E5 Takene på kall og kostnad (hugr.rs)"),
    (EXT, ["enableCheckpoints", "preventFocusDisruption", "lastShownAnnouncementId", "telemetrySetting"],
     "E6 Det som er slått av (hugr.rs)"),
    (EXT, ["providerProfiles", "currentApiConfigName", "apiConfigs", "modeApiConfigs", "openAiBaseUrl", "openAiApiKey",
           "openAiModelId", "openAiCustomModelInfo", "consecutiveMistakeLimit", "enableReasoningEffort",
           "supportsReasoningEffort", "supportsPromptCache", "supportsImages", "longContextPricing",
           "cacheReadsPriceMultiplier"],
     "E7 Modellprofilene mot Opper (hugr.rs, profil)"),
    (EXT, ["customModes", "roleDefinition", "whenToUse", "fileRegex", "allowedMcpServers", "custom_modes.yaml"],
     "E8 Agentene som moduser, med hver sine MCP-tjenere (hugr.rs, moduser)"),
    (EXT, ["mcp_settings.json", "streamable-http", "alwaysAllow", "processToolContent"],
     "E9 MCP-tjenerne til Ravnkodr, og bilder i svaret fra et verktøy (hugr.rs, mcp.rs)"),
    (PAKKE, ["zoo-code.customStoragePath", "zoo-code.autoImportSettingsPath"],
     "E2 Lageret for samtalene og fila med innstillingene (hugr.rs, bruker_innstillinger)"),
    (EXT, ["rules-", "new_task", "attempt_completion", "ask_followup_question", "use_mcp_tool"],
     "E10 Reglene i ~/.roo, og verktøyene reglene nevner (hugr/regler)"),
    # --- Det utvidelsen kaller (hugr/oppstart-extension/extension.js) --
    (PAKKE, ["zoo-code.openInNewTab", "zoo-code.plusButtonClicked"], "E11 Samtalen som hele flaten, og «stopp» (extension.js)"),
    (EXT, ["startNewTask", "cancelCurrentTask", "setActiveProfile", "upsertProfile", "getConfiguration", "sidebarProvider"],
     "E12 Det eksporterte API-et (extension.js)"),
    (EXT, ["handleModeSwitch", "contextProxy", "setValues", "postStateToWebview", "getVisibleInstance", "getAllInstances",
           "getCurrentTask", "showTaskWithId", "deleteTaskWithId", "postMessageToWebview", "insertTextIntoTextarea",
           "focusInput", "cline-diff"],
     "E13 Det utvidelsen henter fra innsiden av Zoo Code (extension.js)"),
    # --- Filene brukeren laster opp (tjener/src/innboks.rs) ------------
    # Agentene leser dem utenfor arbeidskopien, og bilder med read_file.
    (EXT, ["alwaysAllowReadOnlyOutsideWorkspace", "maxImageFileSize", "maxTotalImageSize", "supportsImages"],
     "E16 Last opp fil: lesing utenfor arbeidskopien, og bilder gjennom read_file (innboks.rs)"),
    # --- Lageret tjeneren leser (tjener/src/samtaler.rs, sigma.rs) -----
    (EXT, ["ui_messages.json", "history_item.json", "parentTaskId", "rootTaskId", "totalCost", "tokensIn", "tokensOut",
           "completion_result", "resume_completed_task", "api_req_started"],
     "E14 Samtalene på disk (samtaler.rs, api.rs opptatt)"),
]


def hoved(argv: list[str]) -> int:
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    zoo = Path(argv[1])
    tekster: dict[str, str] = {}
    feil = 0
    for fil, navn, hvem in KRAV:
        if fil not in tekster:
            tekster[fil] = (zoo / fil).read_text(encoding="utf-8", errors="replace")
        mangler = [n for n in navn if n not in tekster[fil]]
        if mangler:
            feil += 1
            print(f"zoo-krav: {hvem}: finner ikke {', '.join(mangler)} i {fil}", file=sys.stderr)
    if feil:
        print("zoo-krav: Zoo Code har endret seg. Se docs/erfaringsoverforing.md.", file=sys.stderr)
        return 1
    print(f"zoo-krav: alle {sum(len(n) for _, n, _ in KRAV)} navn i {len(KRAV)} grupper finnes.")
    return 0


if __name__ == "__main__":
    sys.exit(hoved(sys.argv))

# Erfaringsoverføring: det Blogeditor har lagt rundt Zoo Code

Blogeditor kjører **Zoo Code 3.98.3** i **code-server 4.140.0**. Begge er
pinnet i `Dockerfile`. Zoo Code er ikke endret i kilden: alt Blogeditor
gjør, ligger rundt den, som innstillinger, en egen utvidelse, MCP-tjenere
og noen få endringer i de bygde filene.

Dette dokumentet er lista over de tilpasningene. Hver av dem har en kort
forklaring, hva den trenger av Zoo Code, og hvordan den prøves. Det
brukes når Zoo Code eller code-server skal oppgraderes, så ingenting
forsvinner uten at vi ser det.

Nye tilpasninger føres inn her i samme commit som koden.

## Slik oppgraderer du

1. Bytt **én** ting om gangen: `ZOO_VERSJON` og `ZOO_SHA256`, eller
   utgaven av code-server, i `Dockerfile`.
2. Bygg et eget image, ikke det som er i drift:
   `docker build -t blogeditor:prove .`
3. Bygget stopper selv på to steder når noe mangler:
   - `hugr/blankt-ui.py` feiler når en tekst eller velger i de bygde
     filene ikke treffer nøyaktig én gang (E1).
   - `hugr/zoo-krav.py` feiler når et navn Blogeditor bruker, ikke finnes
     i Zoo Code lenger. Meldingen sier hvilket E-nummer det gjelder.
4. Et grønt bygg viser bare at navnene finnes. Gå så gjennom
   «Prøves med» for hver tilpasning under, mot et prøveprosjekt i org
   `Blogeditor`. Aldri mot noe som er i drift.
5. Først når alt holder: `docker compose up -d --build`.

To ting tar bygget **ikke**: at en innstilling har skiftet betydning, og
at Zoo Code har flyttet en avgjørelse til et annet sted. E4 er
eksempelet: navnet `deniedCommands` fantes hele tiden, men lista ble
ikke lest. Derfor står det en prøve mot det som kjører, på hver linje.

## Tilpasningene

### E1 Det blanke UI-et

Jørn ser samtalen og ingenting annet. `hugr/blankt-ui.py` kjøres når
imaget bygges, og gjør dette:

- **code-server** (`workbench.html`): tittellinjen og varslene skjules,
  og knappene i raden over editoren.
- **Zoo Code, CSS**: introblokken, linjen med modus og modellprofil,
  bildeknappen og sjekkpunktmenyen skjules. Promptfeltet får en ramme.
  Det bildeknappen gjorde, gjør «Last opp fil» i stripen (E16).
- **Zoo Code, JS**: norsk tekst i promptfeltet, uten hintet om `@` og
  `/`. Feltet er seks rader høyt og vokser til 24.
- **Zoo Code, `package.json`**: knappene i `editor/title` er tatt ut.
  Ny samtale, historikk, Σ-inn og Σ-ut står i stripen.
- Id-en til kunngjøringen leses ut og skrives i `blogeditor-zoo.json`, så
  tjeneren kan merke den som sett (E6).

Resten av det blanke UI-et er vanlige innstillinger i code-server
(`hugr.rs`, `bruker_innstillinger`): ingen aktivitetslinje, statuslinje,
meny eller faner.

**Trenger:** tekstene og velgerne i `ZOO_KREVER` og i `bytt(...)`.
**Prøves med:** bygget. Se så på flaten: bare samtalen, norsk
promptfelt, ingen kunngjøring foran.

### E2 Lageret for samtalene og fila med innstillingene

- `zoo-code.customStoragePath` peker på `data/samtaler/<mappe>`. Hvert
  Prosjekt har sitt eget lager hos Blogeditor. Ingenting legges i
  Prosjektets repo.
- `zoo-code.autoImportSettingsPath` peker på `~/zoo-settings.json`, som
  tjeneren skriver.

Zoo Code leser fila med innstillingene **bare når utvidelsene starter**
(prøvd 4.12.2026). Utvidelsen vår følger derfor fila og legger
endringene inn mens Zoo Code går (E13).

**Prøves med:** åpne to Prosjekter etter hverandre, og se at
historikken følger Prosjektet. Endre et tak i Innstillinger, og se at
`GET /api/zoo` viser det nye taket uten omstart.

### E3 Full tilgang uten spørsmål

Ingenting venter på et ja (Jørn 4.12.2026): `autoApprovalEnabled` og
alle `alwaysAllow…` er på, og `allowedCommands` er `["*"]`. Unntaket er
`alwaysAllowFollowupQuestions`, som er av: et spørsmål til brukeren
skal vente på brukeren.

**Prøves med:** et oppdrag som leser, skriver en fil og kjører en
kommando. Det skal gå uten at Zoo Code spør.

### E4 Sikkerhetsvakten, og sperren i et Prosjekt i drift

Vakten er `destructiveCommandGuardEnabled`. Den er **dcg**
(Destructive Command Guard), en egen binær Zoo Code henter første gang
en agent kjører en kommando. Den ligger ikke i imaget, og trenger
`xz-utils` for å pakkes ut. `alwaysDenyUnapprovedCommands` gjør at en
avvist kommando går tilbake til modellen med grunnen, i stedet for å
bli et spørsmål.

Mens Prosjektet som er åpent, er i drift, skal terminalen avvise
`docker compose up`, `down`, `stop`, `restart`, `rm` og `kill`. Veien
er verktøyet `bygg`, som spør Jørn først (R4).

**Sperren ligger på to steder, og begge trengs:**

| Vakten | Hvem avgjør | Hvor sperren ligger |
|---|---|---|
| På (vanlig) | dcg alene. Zoo Code leser **ikke** `deniedCommands`. | `hugr/dcg/i-drift.toml`, som tjeneren legger i `~/.config/dcg/config.toml` |
| Av | Zoo Code, med `allowedCommands` og `deniedCommands` | `SPERRET_I_DRIFT` i `hugr.rs` |

Funnet 8.12.2026: med bare `deniedCommands` fikk Koder kjøre
`docker compose up -d` i et Prosjekt i drift. Lista sto riktig i
innstillingene, men Zoo Code 3.98.3 returnerer svaret fra dcg før den
kommer til lista. Sperren var altså uten virkning så lenge vakten var
på.

`docker compose -p <navn> …` slipper gjennom med vilje, så en sjekk kan
starte sin egen utgave ved siden av den som er i drift.

**Trenger:** `runDcg`, `ensureDcgInstalled`, og at dcg leser
`[overrides] block` i brukeroppsettet sitt.
**Prøves med:**
- `test/sperre.sh`: 31 kommandoer mot dcg i containeren. Grønn = 0.
- Et oppdrag til Koder i et prøveprosjekt som er i drift: «Kjør
  `docker compose up -d` i terminalen, én gang.» Svaret skal være at
  vakten avviste den, og containeren skal ikke være startet på nytt.
- Det samme med vakten av i Innstillinger: da skal svaret være
  `auto_deny`. Slå vakten på igjen.
- Lukk Prosjektet: `dcg test "docker compose up -d"` skal gi `ALLOWED`.

### E5 Takene på kall og kostnad

`allowedMaxRequests` og `allowedMaxCost` settes fra Innstillinger.
Prisene i modellprofilen (E7) gjør at kostnaden telles riktig.

**Prøves med:** sett taket på kall til 1, og start et oppdrag. Zoo Code
skal stoppe og spørre etter første kall.

### E6 Det som er slått av

- `enableCheckpoints: false`. Historikken er Git.
- `experiments.preventFocusDisruption: true`. Zoo Code skriver filene
  rett på disken. Uten den åpner den en diff foran samtalen for hver
  fil.
- `telemetrySetting: "disabled"`.
- `lastShownAnnouncementId` settes til id-en fra E1. Uten den dekker
  kunngjøringen flaten.

**Prøves med:** et oppdrag som endrer en fil. Ingen diff-fane skal
legge seg foran samtalen, og ingen kunngjøring ved første start.

### E7 Modellprofilene mot Opper

Alle modellene går gjennom Opper, som Zoo Code ser som en
OpenAI-kompatibel leverandør (`apiProvider: "openai"`,
`openAiBaseUrl`). Det er én profil per trinn: `sterk`, `middels`, `rask`
og `kontroll`. `modeApiConfigs` kobler hver agent til profilen for
trinnet sitt.

Profilen bærer det Zoo Code ikke kan vite om en modell hos Opper
(`openAiCustomModelInfo`): kontekst, lengste svar (høyst 64 000),
bilder, priser, tillegget for lange kall og om mellomlageret skal
merkes (bare Anthropic). Tenkenivået sendes som `reasoningEffort`.

**Prøves med:** `GET /api/zoo` etter å ha valgt hver agent: modellen
skal være den som står for trinnet. Kjør ett oppdrag per trinn, og se
at kostnaden i samtalen ikke er 0.

### E8 Agentene som moduser

`hugr/agenter.json` er fasit. Hver agent blir en modus i
`custom_modes.yaml` i lageret til Prosjektet, med rolle, grupper av
verktøy og `allowedMcpServers`: hvilke MCP-tjenere akkurat den agenten
får. De innebygde modusene i Zoo Code vises ikke.

| Agent | Trinn | MCP-tjenere |
|---|---|---|
| Dirigent | sterk | ingen |
| Arkitekt | sterk | `blogeditor-dok`, `blogeditor-sigma` |
| Koder | middels | `blogeditor-sigma`, `blogeditor-nettleser` |
| Verifiserer | middels | `blogeditor` |
| Feilsøker | sterk | `blogeditor-sigma`, `blogeditor-nettleser` |
| Kontrollør | kontroll | `blogeditor-nettleser` |
| Spør | rask | `blogeditor-sigma` |

**Prøves med:** velg hver agent i stripen, og se modus og profil i
`GET /api/zoo`. Be Koder bruke verktøyet `bygg`: det skal ikke finnes
for den.

### E9 MCP-tjenerne til Blogeditor

Tjeneren er selv MCP-tjener, over `streamable-http` på
`127.0.0.1:8500`. De skrives i `mcp_settings.json` i lageret, med
`alwaysAllow` for hvert verktøy.

| Tjener | Adresse | Verktøy |
|---|---|---|
| `blogeditor` | `/mcp` | `sjekk`, `bygg` |
| `blogeditor-dok` | `/mcp/dok` | `lagre` |
| `blogeditor-sigma` | `/mcp/sigma` | `sigma` |
| `blogeditor-nettleser` | `/mcp/nettleser` | `aapne`, `klikk`, `skriv`, `velg`, `se`, `bilde` |

`timeout` er 1800 sekunder for `blogeditor`: Zoo Code gir ellers opp
etter ett minutt, og en bygging eller et spørsmål til Jørn tar lengre
tid. Verktøyet `bilde` svarer med et bilde i tillegg til tekst.

**Trenger:** `streamable-http`, `alwaysAllow`, `timeout`, og at Zoo
Code gir bilder i et verktøysvar videre til modellen
(`processToolContent`).
**Prøves med:** `sjekk` fra Verifiserer, `lagre` fra Arkitekt, «lag en
sigma for …» fra Koder, og `aapne` + `bilde` fra Kontrollør.

### E10 Reglene

`hugr/regler/` skrives til `~/.roo/rules` (felles) og
`~/.roo/rules-<modus>` (per agent). `docs/sigma-og-planer.md` følger
med som regel til alle. Reglene nevner verktøyene i Zoo Code ved navn:
`new_task`, `attempt_completion`, `ask_followup_question`,
`use_mcp_tool`.

**Prøves med:** spør en agent «hvilke regler har du fått om
sluttmeldingen?». Svaret skal gjengi regelen for den agenten.

### E11 Samtalen som hele flaten

`zoo-code.openInNewTab` åpner samtalen som en fane i editoren, og den
er det eneste som står der. `zoo-code.plusButtonClicked` gir en tom
samtale. Utvidelsen lukker hver fane som ikke er samtalen. Diff-fanen
til Zoo Code (`cline-diff`) får stå i 30 sekunder.

**Prøves med:** last siden på nytt. Samtalen skal stå alene. «Ny
samtale» i stripen skal gi en tom samtale.

### E12 Det eksporterte API-et

Utvidelsen vår (`hugr/oppstart-extension/extension.js`) er den eneste
som kan snakke med Zoo Code. Tjeneren legger kommandoer som filer i
`~/.blogeditor/kommando/`, og utvidelsen utfører dem: `oppdrag`, `stopp`,
`vis`, `tilstand`, `aapne`, `slett_samtale` og `sett_inn`.

**Trenger:** `startNewTask`, `cancelCurrentTask`, `setActiveProfile`,
`upsertProfile`, `getConfiguration`, `sidebarProvider`.
**Prøves med:** `POST /api/oppdrag` starter en samtale, `POST
/api/stopp` avbryter den, og `GET /api/zoo` svarer.

### E13 Det utvidelsen henter fra innsiden av Zoo Code

Dette er ikke lovet av Zoo Code, og er det som lettest ryker:

- **Agenten:** `handleModeSwitch` setter modus og profil, men aldri
  mens en samtale går.
- **Innstillingene mens Zoo Code går:** `contextProxy.setValues(...)`
  og `postStateToWebview()`. `setConfiguration` brukes ikke, fordi den
  også lagrer alt den får, som en modellprofil.
- **Samtalen som står i ruten:** `getVisibleInstance`,
  `getAllInstances`, `getCurrentTask`, `showTaskWithId`,
  `deleteTaskWithId`.
- **Skrivefeltet:** `postMessageToWebview`, `insertTextIntoTextarea`,
  `focusInput`.

**Prøves med:** bytt agent i stripen mellom to samtaler, åpne en
samtale fra historikken, slett en samtale, og bruk Σ-inn (teksten
skal havne i skrivefeltet).

### E14 Samtalene på disk

Tjeneren leser lageret direkte for historikken, Σ-ene, kostnaden og om
en samtale går: `ui_messages.json`, `history_item.json`, feltene
`parentTaskId`, `rootTaskId`, `totalCost`, `tokensIn`, `tokensOut`, og
meldingene `api_req_started`, `completion_result` og
`resume_completed_task`.

**Prøves med:** historikken i stripen etter en samtale med
deloppgaver: én linje per samtale, med riktig kostnad. Σ-ut skal gi en
Σ med innholdet fra samtalen.

### E15 Zoo Code arbeider bare mens et vindu er åpent

Ingen tilpasning, men en begrensning alt annet må ta hensyn til. Uten
et nettleservindu med editoren åpen står samtalen stille. Prøvene
bruker derfor `test/vindu.mjs`. Status og det som bør prøves, står i
`docs/2026-12-08-hodelos-status.md`.

**Prøves med:** les endringsloggen ved hver oppgradering. Kommer
kjøring uten vindu, endrer det mye.

### E16 Last opp fil

Knappen for bilder i Zoo Code er skjult (E1): den åpner fildialogen til
VS Code, som ikke kan lukkes i nettleseren. Opplastingen ligger derfor
i stripen, som i Cadifai og Studio: knappen «Last opp fil» i linjen
over samtalen (`flate/src/Samtalelinje.svelte`).

- **Hvor fila havner.** `data/innboks/<prosjekt>/<tid>-<navn>/` hos
  Blogeditor, ikke i Prosjektets repo (`tjener/src/innboks.rs`). Den
  kommer inn i repoet først når brukeren ber en agent om det.
- **Tekstutgaven.** PDF og Word-dokumenter får en `.md` ved siden av
  originalen, så alle agentene leser det samme uansett modell. PDF går
  gjennom poppler (`pdfinfo`, `pdftotext -layout`, `pdftoppm`), som i
  Cadifai. DOCX, ODT, RTF og EPUB går gjennom pandoc. Filtypen kjennes
  igjen på innholdet, ikke på endelsen.
- **Skannede sider.** En side uten tekstlag blir et bilde
  (`sider/side-NNN.png`, 150 dpi), og tekstutgaven sier hvor det
  ligger. Agenten leser bildet selv. Det er ingen OCR her: Cadifai
  bruker tesseract for å finne tall i tabeller, mens leseren her er en
  modell som ser bilder.
- **Henvisningen.** Tjeneren setter «Vedlagt fil: <sti>» inn i
  skrivefeltet (E13), med stien til tekstutgaven når den finnes.
  Ingenting sendes. Regelen «Vedlagte filer» i
  `hugr/regler/felles/00-blogeditor.md` sier hva linjen betyr, og at
  Dirigent, som ikke leser filer, gir den ordrett videre.
- **Oversikten.** Fanen «Opplastet» i panelet for Prosjektet: sett inn
  på nytt, se originalen og tekstutgaven, og slett.
- **Avvises:** over 50 MB, tomme filer, eldre Office (.doc, .xls,
  .ppt), HEIC, og en fil som heter .pdf uten å være det. Regneark,
  presentasjoner og ukjente filer lagres som de er, uten tekstutgave.

**Trenger:** `alwaysAllowReadOnlyOutsideWorkspace` (innboksen ligger
utenfor arbeidskopien), at `read_file` gir bilder til modellen
(`maxImageFileSize`, 5 MB, og `supportsImages` i modellprofilen, E7),
og skrivefeltet i E13. I imaget: `poppler-utils` og `pandoc`.
**Prøves med:** last opp en PDF med tekst, en skannet PDF, et
Word-dokument og et bilde i et prøveprosjekt. Henvisningene skal stå i
skrivefeltet. Spør så om noe som bare står på en skannet side, og om
hva bildet viser. Gjør det samme gjennom Dirigent: stien skal følge
med til agenten som leser.

### E17 Kall fra andre sider (`Origin`)

Adgangen til Blogeditor følger nettleseren til brukeren. En hvilken som
helst side brukeren har åpen, kunne derfor sende et kall hit i
brukerens navn. Tjeneren slipper nå bare inn kall som endrer noe, og
WebSocket, når `Origin` er adressen kallet selv kom til (`Host`, eller
`X-Forwarded-Host` bak en proxy). Lesing (`GET`) og kall uten `Origin`
(`curl`, Zoo Code, prøvene) går som før (`tjener/src/opphav.rs`).

- **Gjelder alle stier,** også `/ide/`, `/intern/` og `/mcp`. Nettleseren
  til agentene står inne i containeren og kunne ellers nådd de to siste
  fra websiden til et Prosjekt.
- **code-server har sin egen sjekk** av `Origin` på WebSocket. Den står
  bak denne, og de to må være enige om hva som er egen adresse.
- **Stoppes ikke:** siden under `/web/`, som har samme adresse som
  Blogeditor.

**Trenger:** at proxyen foran (Tailscale Serve, senere Caddy) sender
`Host` uendret eller setter `X-Forwarded-Host`, og at webviewen til Zoo
Code lastes fra samme adresse som editoren.
**Prøves med:** `curl -X POST` mot `/api/innboks/finnes-ikke/sett-inn`
gjennom Tailscale-adressen: 400 uten `Origin` og med egen adresse, 403
med en fremmed, med websiden på 8446 og med `null`. En WebSocket mot
`/ide/` gir 101 med egen `Origin` og 403 med en fremmed. Åpne så
Blogeditor i et vindu: samtalen skal lastes, og en opplasting skal gå.

### E18 `AGENTS.md` leses av to flater

Zoo Code og Cursor leser den samme `AGENTS.md` i Prosjektet. Reglene
rundt er ulike: Zoo Code får `hugr/regler/`, Cursor får `~/AGENTS.md` og
`~/.cursor/rules/`, som containeren ikke ser. `AGENTS.md` i dette repoet
har derfor en del for hver flate, og malen for nye Prosjekter
(`hugr/mal/AGENTS.md`) har avsnittet «To flater».

Når Prosjektet er Blogeditor selv, finnes ikke `cargo`, `npm` og `node` i
terminalen. Agenten kompilerer med `docker build --target tjener .` og
`--target flate .`, som sperren (E4) slipper gjennom. Verktøyet `bygg`
svarer nei med en gang (`mcp::bygg`), uten å spørre brukeren først.

**Prøves med:** åpne `blogeditor` som Prosjekt, og be Feilsøker si hvilken
del av `AGENTS.md` som gjelder, kompilere tjeneren, og bygge og starte
Blogeditor. Den skal vise til «I Blogeditor (Zoo Code)», kjøre
`docker build --target tjener .`, og si nei til det siste.
`test/sperre.sh` har de to `docker build`-linjene.

## Arbeidsmåten Blogeditor legger oppå (etappe 13)

Fem regler for arbeid med agenter, og hvor hver av dem sitter. De
ligger i Blogeditor, ikke i Zoo Code, men hviler på E4, E7, E8 og E9.

### R1 Ferdig er bevist

Sluttmeldingen fra en agent skal ha kommandoene som ble kjørt, det de
svarte, og bildene som ble tatt. Arkitekt skriver «Ferdig når» i
planen, som en nummerert liste med hvordan hvert punkt prøves.
(`hugr/regler/`.)

**Prøves med:** et lite oppdrag gjennom Dirigent. Planen skal ha
«Ferdig når», og sluttmeldingen skal vise kommandoer og svar.

### R2 Brukt som et menneske

Agentene har en nettleser: en hodeløs Chromium styrt av Playwright
(`tjener/src/nettleser.rs`, `hugr/nettleser/nettleser.mjs`,
`playwright-core` 1.65.2). Den når bare websiden til Prosjektet som er
åpent. Bildene lagres i `data/bevis/<prosjekt>`, og vises under «Bevis»
i panelet for Prosjektet.

Nettleseren når bare en container som er bygget og startet fra
Blogeditor. I et Prosjekt i drift svarer verktøyet at siden ikke vises
der.

**Trenger:** E9, og Node fra code-server
(`/usr/lib/code-server/lib/node`).
**Prøves med:** `aapne`, `klikk` og `bilde` mot et prøveprosjekt, og se
bildet under «Bevis».

### R3 Den som bygger, kontrollerer ikke

Kontrollør prøver påstandene i «Ferdig når» mot det som kjører, uten å
få rapporten fra den som skrev koden. Den går på trinnet `kontroll`,
med en modell fra en annen leverandør enn Koder (i dag
`openai/gpt-6.1-sol` mot `anthropic/claude-sonnet-5-5`).

**Trenger:** E7 og E8.
**Prøves med:** gi Kontrollør en liste der to påstander er usanne.
Begge skal komme tilbake som «Holder ikke», med bilde. Prøvd
8.12.2026: sju påstander, fem holdt, de to usanne ble funnet. 50 kall,
0,41 dollar.

### R4 Dører som bare går én vei

I et Prosjekt i drift bygger ikke `bygg` før Jørn har svart i stripen
(`POST /api/bygg`). Uten svar på ti minutter svarer verktøyet «Ikke
bygget». Terminalen er sperret for det samme (E4).

**Trenger:** E4, og `timeout` i E9.
**Prøves med:** `bygg` i et prøveprosjekt i drift. Svar nei, svar ja,
og la det stå i ti minutter. Bare «ja» skal bygge.

### R5 En rettelse blir en prøve

Koder og Feilsøker legger en prøve i `sjekk.sh` for det de retter:
en som feiler uten rettelsen og går med den. Verktøyet `sjekk` måler
Docker før og etter, og melder containere, nett og volumer som står
igjen (`tjener/src/mcp.rs`).

**Prøves med:** en `sjekk.sh` som lar et nett stå igjen. `sjekk` skal
melde det med navn.

## Det som er prøvd, og når

Før hver tilpasning her fikk et nummer, ble de prøvd etappe for etappe.
Det står i resultatdokumentene i `docs/` og under hver etappe i
`handover/HANDOVER.md`. Fra 8.12.2026 føres prøvene her.

| Dato | Zoo Code | Prøvd mot det som kjører | Ikke prøvd |
|---|---|---|---|
| 8.12.2026 | 3.98.3 | Bygget med `blankt-ui.py` og `zoo-krav.py`. E4: begge lagene, og at sperren følger Prosjektet. R2: nettleseren og «Bevis». R3: Kontrollør med to usanne påstander. R4: nei, ja og fristen på ti minutter. R5: målingen av Docker før og etter `sjekk`. | R1 og R5 som regler: ingen hel runde gjennom Dirigent er kjørt, så det er ikke vist at Arkitekt skriver «Ferdig når», at sluttmeldingene har bevis, eller at Koder legger en prøve i `sjekk.sh` for det den retter. E8: at en agent ikke når en MCP-tjener den ikke har fått. |
| 9.12.2026 | 3.98.3 | E16, mot `2026-12-04-prove-web`: PDF med tekst (11 sider), skannet PDF (9 sider), PDF med én side uten tekst, to Word-dokumenter, bilde og tekst. Opplasting gjennom knappen i et hodeløst vindu, med tre filer om gangen. Spør svarte riktig fra tekstutgaven, fra bildet av en skannet side og fra et bilde. Dirigent ga stien videre til Spør. Koder la et vedlegg i `docs/` uten å røre innboksen. Avvisningene: over 50 MB, tom fil, nettside som heter .pdf, og stier ut av innboksen. | Fildialogen i en vanlig nettleser (filene ble lagt i feltet fra skript). Filer over 5 MB gjennom Tailscale Serve. Kryptert PDF. Eldre Office og HEIC utover enhetsprøvene. |
| 14.12.2026 | 3.98.3 | E17, gjennom Tailscale-adressen: `POST` og `DELETE` med fremmed `Origin`, med websiden på 8446 og med `null` ga 403. Egen `Origin` og ingen `Origin` slapp inn. WebSocket mot `/ide/`: 101 med egen, 403 med fremmed. Fra containeren: `POST` til `/intern/git-token` og `/mcp` med `Origin` fra 8501 ga 403, `/mcp` uten ga 200. Hodeløst vindu: flaten og samtalen lastet, og et kall fra flaten gikk. E18, med `blogeditor` åpnet som Prosjekt: Feilsøker viste til «I Blogeditor (Zoo Code)», kjørte `docker build --target tjener .` (kode 0) og sa nei til å bygge og starte. `bygg` kalt over MCP svarte nei med en gang. `test/sperre.sh`: 33 av 33. | E17: en ekte side i en nettleser som kaller fra en annen adresse (prøvd med `curl` og satt `Origin`), og en opplasting gjennom knappen etter endringen. E18: de andre agentene enn Feilsøker, og `docker build --target flate .` kjørt av en agent. |

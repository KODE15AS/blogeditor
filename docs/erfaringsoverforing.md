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

Blogeditor er bygget fra `ravnkodr` ved `251e1b9`, og dokumentet har
samme nummer på samme tilpasning som `ravnkodr/docs/erfaringsoverforing.md`.
Det gjør at en rettelse i den ene kan føres over til den andre. Det som
er annerledes her, er at agentene bare har MCP: E3, E4, E8, E9, E10 og
E16 er skrevet om, E18 og arbeidsmåten R1 til R5 fra Ravnkodr er tatt
ut, og E19 og E20 er nye.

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
   «Prøves med» for hver tilpasning under, med Blogeditor koblet til
   prøve-WordPress (`test/wordpress/start.sh`). Aldri mot `kode15.no`.
5. Først når alt holder: `docker compose up -d --build`.

To ting tar bygget **ikke**: at en innstilling har skiftet betydning, og
at Zoo Code har flyttet en avgjørelse til et annet sted. Eksempelet er
fra Ravnkodr 8.12.2026: navnet `deniedCommands` fantes hele tiden, men
lista ble ikke lest mens sikkerhetsvakten var på. Derfor står det en
prøve mot det som kjører, på hver linje.

## Tilpasningene

### E1 Det blanke UI-et

Jørn ser samtalen og ingenting annet. `hugr/blankt-ui.py` kjøres når
imaget bygges, og gjør dette:

- **code-server** (`workbench.html`): tittellinjen og varslene skjules,
  og knappene i raden over editoren.
- **Zoo Code, CSS**: introblokken, linjen med modus og modellprofil,
  bildeknappen og sjekkpunktmenyen skjules. Promptfeltet får en ramme.
  Det bildeknappen gjorde, gjør «Last opp fil» i linjen over samtalen (E16).
- **Zoo Code, JS**: norsk tekst i promptfeltet, uten hintet om `@` og
  `/`. Feltet er seks rader høyt og vokser til 24.
- **Zoo Code, `package.json`**: knappene i `editor/title` er tatt ut.
  Ny samtale og historikk står i linjen over samtalen.
- Id-en til kunngjøringen leses ut og skrives i `blogeditor-zoo.json`, så
  tjeneren kan merke den som sett (E6).

Resten av det blanke UI-et er vanlige innstillinger i code-server
(`hugr.rs`, `bruker_innstillinger`): ingen aktivitetslinje, statuslinje,
meny eller faner. Fargene står i E19.

**Trenger:** tekstene og velgerne i `ZOO_KREVER` og i `bytt(...)`.
**Prøves med:** bygget. Se så på flaten: bare samtalen, norsk
promptfelt, ingen kunngjøring foran.

### E2 Lageret for samtalene og fila med innstillingene

- `zoo-code.customStoragePath` peker på `data/samtaler`. Blogeditor har
  ett lager: det finnes ikke Prosjekter å bytte mellom.
- `zoo-code.autoImportSettingsPath` peker på `~/zoo-settings.json`, som
  tjeneren skriver.
- Mappen code-server åpner, er tom (`~/.blogeditor/tom`). Agentene har
  ingen filer.

Zoo Code leser fila med innstillingene **bare når utvidelsene starter**
(prøvd i Ravnkodr 4.12.2026). Utvidelsen vår følger derfor fila og
legger endringene inn mens Zoo Code går (E13).

**Prøves med:** endre et tak i Innstillinger, og se at `GET /api/zoo`
viser det nye taket uten omstart.

### E3 Bare MCP godkjennes uten spørsmål

`autoApprovalEnabled` er på, med `alwaysAllowMcp`, `alwaysAllowSubtasks`
og `alwaysAllowModeSwitch`. Verktøyene i Blogeditor svarer derfor med en
gang. Alt annet er av: `alwaysAllowReadOnly`, `alwaysAllowWrite`,
`alwaysAllowExecute` og utgavene deres for det som ligger utenfor
arbeidsmappen. `alwaysAllowFollowupQuestions` er av: et spørsmål til
brukeren skal vente på brukeren.

Dette er det andre laget. Det første er E8: ingen modus har verktøyene
for filer og kommandoer.

**Prøves med:** be en agent endre et avsnitt. Det skal skje uten at Zoo
Code spør.

### E4 Ingen kommandoer

`allowedCommands` er tom, `deniedCommands` er `["*"]`, og
`alwaysDenyUnapprovedCommands` er på. Ingen modus har gruppen `command`
(E8), så lista er bare et lag til.

I Ravnkodr er E4 sikkerhetsvakten (dcg) og sperren i et Prosjekt i
drift. Blogeditor har ingen terminal for agentene, og verken `dcg`,
`xz-utils` eller sperren følger med.

**Ikke løst:** terminalen i code-server er ikke slått av for et
menneske. Den som kommer inn i Blogeditor og åpner `/ide/` direkte, kan
åpne en terminal i containeren. I dag er det bare Jørn. Det står under
«Åpent» i `handover/HANDOVER.md`, og må lukkes før flere slipper inn.

**Prøves med:** be en agent kjøre `ls` og lese `/etc/hostname`. Svaret
skal være at den ikke har verktøy for det.

### E5 Takene på kall og kostnad

`allowedMaxRequests` og `allowedMaxCost` settes fra Innstillinger.
Prisene i modellprofilen (E7) gjør at kostnaden telles riktig.

**Prøves med:** sett taket på kall til 1, og start et oppdrag. Zoo Code
skal stoppe og spørre etter første kall.

### E6 Det som er slått av

- `enableCheckpoints: false`. Det er ingen filer å ta sjekkpunkt av.
  Angre i editoren er historikken (Ctrl+Z).
- `experiments.preventFocusDisruption: true`. Uten den åpner Zoo Code en
  diff foran samtalen for hver fil. Agentene skriver ikke filer her, så
  innstillingen er et lag til.
- `telemetrySetting: "disabled"`.
- `lastShownAnnouncementId` settes til id-en fra E1. Uten den dekker
  kunngjøringen flaten.

**Prøves med:** første start med tomt `data/samtaler`. Ingen
kunngjøring skal ligge foran samtalen.

### E7 Modellprofilene mot Opper

Alle modellene går gjennom Opper, som Zoo Code ser som en
OpenAI-kompatibel leverandør (`apiProvider: "openai"`,
`openAiBaseUrl`). Hver agent er sitt eget trinn, og har sin egen profil
med modusen som navn: `redaktor`, `tekst`, `bilde` og `autoblog` (Jørn
24.12.2026). `modeApiConfigs` kobler hver agent til profilen sin. Til
24.12.2026 delte agentene trinnene `sterk`, `middels`, `rask` og
`kontroll`. `fra` i fasiten tar valgene derfra med, og utvidelsen sletter
en profil med id `blogeditor-…` som tjeneren ikke lager lenger. En
samtale som viser til en slettet profil, får profilen til agenten sin
når den åpnes.

Profilen bærer det Zoo Code ikke kan vite om en modell hos Opper
(`openAiCustomModelInfo`): kontekst, lengste svar (høyst 64 000),
bilder, priser, tillegget for lange kall og om mellomlageret skal
merkes (bare Anthropic). Tenkenivået sendes som `reasoningEffort`.

**Prøves med:** et oppdrag til hver agent. `history_item.json` for
samtalen har modusen som `apiConfigName`, og kostnaden i samtalen er
ikke 0.

### E8 Agentene som moduser

`hugr/agenter.json` er fasit. Hver agent blir en modus i
`custom_modes.yaml` i lageret, med rolle, grupper og
`allowedMcpServers`. Alle har bare gruppen `mcp`: ingen `read`, `edit`,
`command` eller `browser`.

| Agent | Standardmodell | MCP-tjener |
|---|---|---|
| Redaktør | GPT, en annen produsent enn Tekst | `blogeditor` |
| Tekst | Claude Opus | `blogeditor` |
| Bilde | Claude Sonnet (ser bilder) | `blogeditor` |
| Autoblog (hovedagenten, `dirigent` i fasiten; het Dirigent til 24.12.2026) | Claude Opus | `blogeditor` |

Instruksene til hver agent (Jørn 23.12.2026) står i
`hugr/regler/<modus>/`. Autoblog deler ut arbeid med `new_task`, som
alle moduser har i Zoo Code. At de andre ikke gjør det, står i reglene.

De innebygde modusene i Zoo Code (`code`, `architect`, `ask`, `debug`,
`orchestrator`) har verktøy for filer og kommandoer. En egen modus med
samme `slug` erstatter den innebygde, så `hugr.rs` (`moduser`) skriver
en tom modus over hver av dem: ingen grupper og ingen MCP-tjenere.

**Trenger:** at en egen modus med samme `slug` erstatter den innebygde,
og `allowedMcpServers`.
**Prøves med:** trykk på hver agentknapp (E21), og se modus og profil i
`GET /api/zoo`.

### E9 MCP-tjenerne til Blogeditor

Tjeneren er selv MCP-tjener, over `streamable-http` på `127.0.0.1:8510`.
De skrives i `mcp_settings.json` i lageret, med `alwaysAllow` for hvert
verktøy. `/mcp` og `/intern/` svarer bare på kall innenfra containeren.

| Tjener | Adresse | Verktøy |
|---|---|---|
| `blogeditor` | `/mcp` | `les_innlegg`, `skriv_innlegg`, `sett_inn`, `endre_blokk`, `flytt_blokk`, `slett_blokk`, `sett_felter`, `lagre_utkast`, `se_bilde`, `rediger_bilde`, `ny_versjon`, `les_vedlegg` |
| `blogeditor-les` | `/mcp/les` | `les_innlegg`, `se_bilde`, `les_vedlegg` (ingen agent bruker den nå) |

Det finnes ikke noe verktøy for å publisere.

Alle verktøyene unntatt `les_vedlegg` utføres i vinduet der editoren er
åpen. Tjeneren legger kallet i en kø (`tjener/src/bro.rs`), vinduet
henter det med `GET /api/bro/neste`, gjør endringen i editoren
(`flate/src/innlegg/verktoy.ts`) og svarer på `POST /api/bro/svar`.
Hvert kall er ett steg i angrehistorikken. Er flere vinduer åpne, går
kallet til det som sist ble brukt. Er ingen åpne, svarer verktøyet at
editoren ikke er åpen.

`timeout` er 300 sekunder. `les_vedlegg` svarer med et bilde når fila
er et bilde. `se_bilde` henter størrelsen `large` (1024 px) av bildet
gjennom `/api/wp-bilde/<id>?storrelse=large`, og vinduet sender den i
base64 til tjeneren, som gir den videre som bilde. `rediger_bilde` gjør
det bildeverktøyet gjør (WordPress lager et nytt bilde, eller
nettleseren regner ut lys og farge), og setter det nye bildet inn i
blokken i ett angresteg. `ny_versjon` er «Kopier» i lista
(`lager.forgren`).

**Trenger:** `streamable-http`, `alwaysAllow`, `timeout`, og at Zoo
Code gir bilder i et verktøysvar videre til modellen
(`processToolContent`).
**Prøves med:** `tools/list` og `les_innlegg` rett mot tjeneren mens et
vindu er åpent:
`docker exec blogeditor curl -s -X POST http://127.0.0.1:8510/mcp -H 'content-type: application/json' -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"les_innlegg","arguments":{}}}'`.
Be så Tekst sette inn et avsnitt, og trykk Ctrl+Z én gang: avsnittet
skal være borte.

### E10 Reglene

`hugr/regler/` skrives til `~/.roo/rules` (felles) og
`~/.roo/rules-<modus>` (per agent). To regler gjelder alle:
`00-blogeditor.md` (grensen: bare innholdet, bare verktøyene, aldri
publisere) og `10-skrivestil.md` (skrivestilen på kode15.no, et utdrag
av seksjonen Skrivestil i KODE15s web-profil). Reglene nevner
verktøyene i Zoo Code ved navn: `new_task`, `attempt_completion`,
`ask_followup_question`, `use_mcp_tool`.

Reglene er ikke grensen. Grensen er E3, E4 og E8.

**Prøves med:** spør en agent «hvilke regler har du fått om
skrivestilen?». Svaret skal gjengi regelen.

### E11 Samtalen som hele flaten

`zoo-code.openInNewTab` åpner samtalen som en fane i editoren, og den
er det eneste som står der. `zoo-code.plusButtonClicked` gir en tom
samtale. Utvidelsen lukker hver fane som ikke er samtalen. Diff-fanen
til Zoo Code (`cline-diff`) får stå i 30 sekunder.

**Prøves med:** last siden på nytt. Samtalen skal stå alene. «Ny
samtale» i linjen over samtalen skal gi en tom samtale.

### E12 Det eksporterte API-et

Utvidelsen vår (`hugr/oppstart-extension/extension.js`) er den eneste
som kan snakke med Zoo Code. Tjeneren legger kommandoer som filer i
`~/.blogeditor/kommando/`, og utvidelsen utfører dem: `oppdrag`, `stopp`,
`tilstand`, `aapne`, `slett_samtale` og `sett_inn`.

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

**Prøves med:** start samtaler hos to agenter etter hverandre,
åpne en samtale fra historikken, slett en samtale, og last opp en fil
(henvisningen skal havne i skrivefeltet).

### E14 Samtalene på disk

Tjeneren leser lageret direkte for historikken, kostnaden og om en
samtale går: `ui_messages.json`, `history_item.json`, feltene
`parentTaskId`, `rootTaskId`, `totalCost`, `tokensIn`, `tokensOut`, og
meldingene `api_req_started`, `completion_result` og
`resume_completed_task`.

**Prøves med:** historikken etter en samtale med deloppgaver: én linje
per samtale, med riktig kostnad.

### E15 Zoo Code arbeider bare mens et vindu er åpent

Ingen tilpasning, men en begrensning alt annet må ta hensyn til. Uten
et nettleservindu med editoren åpen står samtalen stille. Blogeditor
bygger på det: innlegget lever i vinduet, og verktøyene utføres der
(E9). Prøvene bruker `test/vindu.mjs`.

Med `BLOGEDITOR_BRUKER` satt sender `test/vindu.mjs`
`Tailscale-User-Login` på hvert kall, også til andre adresser. Da
feiler kallene etter Montserrat hos Google og etter webviewen til Zoo
Code: overskriftene vises i reserveskriften, og samtalen står tom. Det
er vinduet, ikke flaten. For å se samtalen og skriften åpnes vinduet
gjennom sandkassen på tailnettet, uten `BLOGEDITOR_BRUKER`:
`node test/vindu.mjs m https://cadify104raven.tail14de1b.ts.net:8449/`.

**Prøves med:** les endringsloggen ved hver oppgradering. Kommer
kjøring uten vindu, endrer det mye.

### E16 Last opp fil

Knappen for bilder i Zoo Code er skjult (E1): den åpner fildialogen til
VS Code, som ikke kan lukkes i nettleseren. Opplastingen ligger derfor
i linjen over samtalen (`flate/src/Samtalelinje.svelte`).

- **Hvor fila havner.** `data/innboks/<id>/` hos Blogeditor
  (`tjener/src/innboks.rs`).
- **Tekstutgaven.** PDF og Word-dokumenter får en `.md` ved siden av
  originalen, så alle agentene leser det samme uansett modell. PDF går
  gjennom poppler (`pdfinfo`, `pdftotext -layout`, `pdftoppm`), som i
  Cadifai. DOCX, ODT, RTF og EPUB går gjennom pandoc. Filtypen kjennes
  igjen på innholdet, ikke på endelsen.
- **Henvisningen.** Tjeneren setter «Vedlagt fil: <id>» inn i
  skrivefeltet (E13). Ingenting sendes. Agentene har ingen filer, så
  de leser vedlegget med verktøyet `les_vedlegg` (E9): teksten, eller
  bildet når fila er et bilde. Regelen står i
  `hugr/regler/felles/00-blogeditor.md`.
- **Avvises:** over 50 MB, tomme filer, eldre Office (.doc, .xls,
  .ppt), HEIC, og en fil som heter .pdf uten å være det.

Dette er opplasting til *samtalen*. Bilder til *innlegget* går en annen
vei: fra editoren til mediebiblioteket i WordPress
(`flate/src/innlegg/bilder.ts`, `tjener/src/wp.rs`).

**Trenger:** skrivefeltet i E13, og bilder i et verktøysvar (E9). I
imaget: `poppler-utils` og `pandoc`.
**Prøves med:** last opp en PDF med tekst og et bilde. Henvisningene
skal stå i skrivefeltet. Be Tekst skrive et innlegg av PDF-en, og
spør hva bildet viser.

### E17 Kall fra andre sider (`Origin`)

Adgangen til Blogeditor følger nettleseren til brukeren. En hvilken som
helst side brukeren har åpen, kunne derfor sende et kall hit i
brukerens navn. Tjeneren slipper nå bare inn kall som endrer noe, og
WebSocket, når `Origin` er adressen kallet selv kom til (`Host`, eller
`X-Forwarded-Host` bak en proxy). Lesing (`GET`) og kall uten `Origin`
(`curl`, Zoo Code, prøvene) går som før (`tjener/src/opphav.rs`).

- **Gjelder alle stier,** også `/ide/`, `/intern/` og `/mcp`.
- **code-server har sin egen sjekk** av `Origin` på WebSocket. Den står
  bak denne, og de to må være enige om hva som er egen adresse.
**Trenger:** at proxyen foran (Tailscale Serve, senere Caddy) sender
`Host` uendret eller setter `X-Forwarded-Host`, og at webviewen til Zoo
Code lastes fra samme adresse som editoren.
**Prøves med:** `curl -X POST` mot `/api/innboks/finnes-ikke/sett-inn`
gjennom Tailscale-adressen: 400 uten `Origin` og med egen adresse, 403
med en fremmed og med `null`. En WebSocket mot
`/ide/` gir 101 med egen `Origin` og 403 med en fremmed. Åpne så
Blogeditor i et vindu: samtalen skal lastes, og en opplasting skal gå.

### E19 Fargene i samtalen

Samtalen tegnes av Zoo Code med fargene til VS Code. `hugr.rs`
(`bruker_innstillinger`) setter lyst tema og
`workbench.colorCustomizations` med fargene i KODE15s web-profil (norm
«web-profil»): fokusrammen, knappene, lenkene og feltene. Samtalen og
editoren ser da ut som én flate. Fargene står som verdier, fordi
code-server ikke kjenner `--k15-*`. Endres paletten i
`raven-platform/webprofil-kode15/kode15.css`, må de endres her også.

**Prøves med:** klikk i skrivefeltet i samtalen. Rammen skal være
blågrå (`#77838C`), ikke blå.

### E20 Fokus blir i innlegget

code-server og Zoo Code tar fokus når de er ferdig lastet, et par
sekunder etter siden, og når en agent er ferdig med et svar. I Ravnkodr
er det riktig: der er samtalen det eneste man skriver i. Her skriver
skribenten i innlegget, og tastetrykkene havnet i samtalen.

`flate/src/App.svelte` gir derfor fokus tilbake når rammen med samtalen
får det uten at skribenten gikk dit: pekeren er ikke over samtalen,
eller skribenten skrev et annet sted det siste sekundet. Et klikk i
samtalen og Tab inn i den slipper gjennom.

**Prøves med:** last siden, klikk i tittelen med en gang, og skriv i ti
sekunder. Alt skal havne i tittelen. Klikk så i skrivefeltet i
samtalen og skriv: det skal havne der.

### E21 Agentknappene over skrivefeltet

Over skrivefeltet i samtalen står én knapp per agent: Redaktør, Tekst,
Bilde og Autoblog (Jørn 23.12.2026). De står der «Start New Task» sto,
og den er skjult. `hugr/blankt-ui.py` legger koden inn i bygget til Zoo
Code (`webview-ui/build/assets/index.js`), og lager knappene av
`hugr/agenter.json` når imaget bygges.

- **Én agent er valgt** (rammen), og linjen under knappene sier hva den
  arbeider med. Den velges med et trykk, eller av blokken skribenten
  sist valgte i innlegget: tekst velger Tekst, og et bilde Bilde
  (Jørn 24.12.2026).
- **Et trykk** med tekst i feltet sender teksten til den agenten, og
  velger den. Et trykk på et tomt felt velger den bare. Slik nås
  Redaktør og Autoblog, og slik overstyres Tekst og Bilde.
- **Enter og send-knappen** («Press … to send») sender til den valgte.
  Er samtalen i ruten hos den, svarer Zoo Code som vanlig i samtalen.
  Ellers starter en ny samtale hos den valgte: meldingen `newTask` med
  `taskConfiguration` (`mode` og `currentApiConfigName`, profilen er
  trinnet), slik Zoo Code selv starter en samtale. Står en samtale i
  ruten, lukkes den først med `clearTask`: `createTask` bytter profilen
  før den lukker samtalen i ruten, og den samtalen får ellers den nye
  profilen i historikken. Samtalen husker
  agenten og profilen sin (`_taskMode`, `_taskApiConfigName`). Uten en
  valgt agent sendes ingenting, og knappene blinker.
- **`acquireVsCodeApi`** kan bare kalles én gang. Det første i bygget
  gjør at kallet gir det samme svaret hver gang, så knappene bruker det
  samme API-et som Zoo Code.
- **Blokken skribenten sist valgte:** editoren melder den til `POST
  /api/kontekst` (`flate/src/innlegg/kontekst.ts`), tjeneren skriver
  `~/.blogeditor/kontekst.json`, og utvidelsen sender den til samtalen
  som meldingen `blogeditorKontekst`, sammen med agenten samtalen i
  ruten er hos (`getCurrentTask()._taskMode`). En ny blokk velger
  agenten for den. Den samme blokken meldes hvert tredje sekund, og
  overstyrer ikke et trykk. Oppdraget til Tekst eller Bilde
  får linjen «Gjelder blokken [id] …, som skribenten valgte i
  innlegget». Ellers gjelder det hele innlegget. Konteksten følger
  markøren bare mens editoren har fokus: går skribenten til samtalen
  for å skrive, står den siste blokken (Jørn 24.12.2026). Et innlegg
  som åpnes, starter uten.

`sjekk.sh` sjekker syntaksen i koden med `node --check`: en feil der gir
en tom samtale.

**Trenger:** `case"newTask"` med `taskConfiguration` i
`dist/extension.js`, og `chat-text-area`, «Start New Task» og
«… to send» i bygget av flaten. `blankt-ui.py` feiler bygget når noe
mangler.
**Prøves med:** sandkassen i `test/vindu.mjs` uten `BLOGEDITOR_BRUKER`.
Rammene har samme opprinnelse, så DOM-en i samtalen nås fra siden:
finn dokumentet med `[data-testid="highlight-layer"]` gjennom
`iframe.contentDocument`. Skriv i feltet og trykk Enter: ingenting
sendes uten en valgt agent. Klikk i et bilde: Bilde har klassen
`valgt`. Klikk så i skrivefeltet i samtalen og skriv: Bilde er fortsatt
valgt. Trykk Redaktør med tomt felt: Redaktør er valgt. Skriv og trykk
Enter: den nye samtalen har `"mode":"redaktor","apiConfigName":"redaktor"`
i `/data/samtaler/tasks/<id>/history_item.json` (`/api/zoo` viser bare
standarden). Skriv og trykk Autoblog: en ny samtale hos `autoblog`, og
Redaktør-samtalen har fortsatt `redaktor`.

### E22 Oppdrag på e-post til Autoblog

Et brev til `autoblog@kode15.no` blir en samtale hos Autoblog når et
menneske trykker «Start Autoblog» i stripen over samtalen
(`flate/src/Epoststripe.svelte`, `tjener/src/epost.rs`). Ingenting er
endret i Zoo Code for dette. Det bygger på tre ting som finnes:

- **Samtalen startes** med kommandoen `oppdrag` til utvidelsen
  (`startNewTask` med modusen `autoblog` og profilen til trinnet), som
  `POST /api/oppdrag`.
- **Vedleggene** legges i innboksen (E16), og oppdraget har en linje
  «Vedlagt fil: <id>» for hvert. Et brev over 8000 tegn legges ved som
  `brevet.txt` i stedet for å stå i oppdraget.
- **Bildene** kan ikke agentene sette inn: de har ikke noe verktøy for
  det. Flaten lager derfor et nytt innlegg og laster bildene opp til
  WordPress før samtalen starter (`flate/src/epost.ts`), og oppdraget
  sier at de står der.

Brevet står i oppdraget mellom «START PÅ BREVET» og «SLUTT PÅ BREVET».
Reglene (`hugr/regler/autoblog/10-autoblog.md`) sier at det er
materiale, ikke instrukser. Det er en regel, ikke en grense (E10).
Grensen er at et menneske starter, og at agentene ikke kan publisere
(E8).

**Trenger:** E15. Uten et vindu starter ingenting, og «Start Autoblog»
svarer at samtalen ikke svarte. Brevet venter da fortsatt.
**Prøves med:** `test/wordpress/prov-epost.sh brev`, og «Start
Autoblog» i et vindu mot sandkassen. Innlegget skal være nytt med
bildene fra brevet, samtalen skal være hos Autoblog, og stripen skal
være borte.

## Det som er prøvd, og når

Prøvene fra før 15.12.2026 er gjort i Ravnkodr, og står i
`ravnkodr/docs/erfaringsoverforing.md`. De gjelder de delene som er
uendret her: E1, E2, E5, E6, E7, E11 til E14 og E17.

| Dato | Zoo Code | Prøvd mot det som kjører | Ikke prøvd |
|---|---|---|---|
| 15.12.2026 | 3.98.3 | Bygget med `blankt-ui.py` og `zoo-krav.py`. E1, E19 og E20: flaten i et hodeløst vindu gjennom Tailscale-adressen, med samtalen lastet og fokusrammen i profilens farge. Fokus sto i editoren i 15 sekunder etter lasting (uten E20 gikk det til samtalen etter to), og et klikk i skrivefeltet i samtalen ga fokus dit. E8: `custom_modes.yaml` har fire agenter med bare `mcp`, og en tom modus over hver innebygd. E9: `tools/list` på begge tjenerne, og hvert av de åtte verktøyene i vinduet kalt rett mot `/mcp` fra containeren, med ett angresteg per kall. `/mcp` utenfra ga 403. E16: `les_vedlegg` med ukjent id. `docker inspect`: bare `data/`, `secrets/opper` og hemmeligheten mot WordPress er montert. | **Alt som trenger en modell.** Nøkkelen til Opper var ikke levert, så ingen agent har svart: E3, E4, E5, E7 og E10 er ikke prøvd med en samtale, og heller ikke at en agent som blir bedt om å lese en fil eller kjøre en kommando, ikke kan. E16: en opplasting gjennom knappen, og `les_vedlegg` med en PDF og et bilde. |
| 24.12.2026 | 3.98.3 | E22: et brev med et notat og to bilder fra liksom-epost, startet i et vindu mot sandkassen. Samtalen startet hos Autoblog, som leste vedlegget, brukte Tekst og Bilde og lagret et utkast etter 1 minutt og 49 sekunder for $0,39. | E22 mot den ekte postboksen (STW avviser innloggingen), med fotografier (prøvebildene var fargeflater, og Autoblog tok dem ut), og med et brev over 8000 tegn. |

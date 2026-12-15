# Zoo Code-orkestrering: gjennomgang av mulighetene

4.12.2026, Chat 1. Jørn ba om en full gjennomgang av dokumentet
«2026 12 02 ZooCode orkestrering av agenter i Opper». Dokumentet er et
svar fra Googles AI-modus om hvordan Zoo Code deler en oppgave på flere
agenter. Mulighetene det beskriver, skal gjøres tilgjengelige i Ravnkodr.

Gjennomgangen holder hver påstand opp mot koden til Zoo Code. **Ingenting
er kjørt.** Det som står som «lest», er lest i koden. Det som må prøves,
står samlet til slutt.

## Konklusjon

Kjernen i dokumentet stemmer. Zoo Code har en innebygd Orchestrator som
deler ut én deloppgave om gangen til en modus med egen rolle, egne
verktøy og egen modell, og som får et sammendrag tilbake. Cadifai kjører
dette i dag, i logikkjedene.

Tre påstander stemmer ikke slik de står:

- **`.zoorules` finnes ikke.** Filene heter fortsatt det de het i Roo
  Code: `.roo/rules/`, `.roo/rules-<modus>/`, `.roorules` og `.roomodes`.
- **En modus kan ikke begrenses til bestemte kommandoer.** En modus har
  terminalen eller har den ikke. Lista over tillatte kommandoer er felles
  for alle modusene.
- **Sikkerhetsvakten (DCG) er ikke på fra før.** Den må slås på, og den
  henter et program fra GitHub første gang. I versjonen vi kjører,
  stopper en avvist kommando hele kjeden og venter på et menneske.

Tre ting dokumentet ikke nevner, betyr mer for Ravnkodr enn det som står
der:

- **Det er ingen samtidighet.** Forelderen settes til side til barnet har
  svart.
- **Vi ligger to måneder bak.** Cadifai kjører en forhåndsutgave fra
  3.10.2026. Flere av hindringene for arbeid uten menneske er rettet
  siden.
- **Repoet til Zoo Code har en CLI** som kjører agenten uten editor og
  uten nettleser.

## Grunnlaget

| Kilde | Hva |
|---|---|
| Zoo Code 3.87.100557 (3.10.2026) | `dist/extension.js` hentet ut av imaget `cadifai-hugr:v1`. Det er versjonen Cadifai kjører. Open VSX merker den som forhåndsutgave. |
| Zoo Code 3.99.100837 (4.12.2026) | Nyeste på Open VSX, lastet ned i dag. Også en forhåndsutgave. Koden og endringsloggen er lest. |
| Zoo Code 3.98.3 (28.11.2026) | Siste stabile utgave. Bare endringsloggen er lest, ikke koden. |
| [Zoo-Code-Org/Zoo-Code](https://github.com/Zoo-Code-Org/Zoo-Code) | `apps/cli` og `packages/ipc`, README-ene. |
| [docs.zoocode.dev](https://docs.zoocode.dev) | Sidene om Boomerang Tasks, moduser, egne moduser og automatisk godkjenning. Sist oppdatert 6.5.2026, altså eldre enn koden. |
| Cadifai | `docs/2026-11-24-logikkjede.md` kapittel 8 og 14, og `docs/2026-11-28-hugren-svartid-og-modeller.md`. Det er det eneste vi selv har prøvd. |

Dokumentet lenker også til en wiki, en gist og en samling ledetekster fra
tredjepart. De er ikke lest.

## Påstand for påstand

| # | Påstanden | Vurdering | Grunnlag |
|---|---|---|---|
| 1 | Zoo Code har en innebygd Orchestrator Mode (Boomerang Tasks) | Stemmer | Modusen `orchestrator` ligger i koden, i begge versjonene. |
| 2 | Orchestrator får ikke redigere kode | Stemmer, og mer til | Modusen har ingen verktøygrupper. Den kan heller ikke lese filer eller kjøre kommandoer. Det er bevisst: konteksten skal ikke fylles med fillesing. Kan overstyres ved å definere modusen på nytt. |
| 3 | Den kan settes til alltid å starte hos Architect | Stemmer, som instruks | Instruksen til en innebygd modus kan byttes (`customInstructions`, eller regler i `.roo/rules-orchestrator/`). Det er en beskjed til modellen, ikke en sperre. |
| 4 | Deloppgaver startes med `new_task` i en valgt modus, med rent kontekstvindu | Stemmer | Verktøyet tar `mode`, `message` og `todos`. Barnet får bare meldingen. |
| 5 | Bare et sammendrag går tilbake | Stemmer | Det barnet skriver i `attempt_completion`, er alt forelderen ser. |
| 6 | Kjeden går av seg selv | Stemmer, med to innstillinger | `alwaysAllowSubtasks` og `alwaysAllowModeSwitch`. Cadifai har begge på. |
| 7 | Egne agenter med egen modell og egne verktøy | Stemmer | Egne moduser i `.roomodes` (YAML eller JSON), og modell per modus i `modeApiConfigs`. Prøvd i Cadifai 25.11.2026. |
| 8 | En `qa-verifier` som bare får kjøre `cargo test` og `npm test` | **Stemmer ikke** | Verktøygruppene er `read`, `edit`, `command` og `mcp`. Bare `edit` kan snevres inn, med et mønster for filnavn. `allowedCommands` og `deniedCommands` er felles for alle modusene. |
| 9 | Reglene kan ligge i `.zoorules` | **Stemmer ikke** | Navnet finnes ikke i koden, verken i 3.87 eller 3.99. |
| 10 | Fast rekkefølge: Architect, Code, QA, og Debug når testen feiler | Delvis | Det kan stå i instruksen, og en god modell følger den som regel. Ingenting håndhever den. |
| 11 | Automatisk godkjenning av lesing, skriving og kommandoer | Stemmer | Egne innstillinger for hver, og for filer utenfor arbeidsmappen. |
| 12 | La den innebygde Destructive Command Guard stå på | Delvis | Se «Sikkerhetsvakten» under. |
| 13 | Fra én ledetekst til ferdig testet kode uten et klikk | Delvis | Det gjenstår tre ting som kan stoppe kjeden. Se «Det som fortsatt stopper kjeden» under. |

### Sikkerhetsvakten (DCG)

Lest i koden:

- **Den er av som standard** (`destructiveCommandGuardEnabled`).
- **Den er ikke Zoo Codes egen.** Det er programmet
  [destructive_command_guard](https://github.com/Dicklesworthstone/destructive_command_guard),
  skrevet i Rust av en tredjepart. Zoo Code laster ned versjon 0.7.7 fra
  GitHub første gang vakten trengs, og kontrollerer sjekksummen.
- **Med vakten på brukes ikke listene.** `allowedCommands` og
  `deniedCommands` hoppes over. Vakten avgjør alene.
- **I 3.87 blir en avvist kommando et spørsmål til brukeren.** Uten et
  menneske blir kjeden stående.
- **Fra 3.88 kan avvisningen gå tilbake til modellen**
  (`alwaysDenyUnapprovedCommands`). Da får modellen grunnen og kan velge
  en annen kommando. Det er dette som gjør vakten brukbar uten menneske.
- **3.92 rettet en oppstartsfeil for vakten i fjernarbeidsflater.**
  code-server er en slik.

Cadifai bruker ikke vakten. Der er alle kommandoer tillatt
(`allowedCommands: ["*"]`), og vernet er at containeren er stengt inne.
Ravnkodr skal ha full tilgang (Jørn 4.12.2026). Da er vakten det eneste
som står mellom en modell og en ødeleggende kommando.

### Det som fortsatt stopper kjeden

Med alt over slått på er det tre ting som kan få en kjede til å vente på
et menneske:

- **Oppfølgingsspørsmål.** Zoo Code kan svare selv med det første
  forslaget etter en frist (`alwaysAllowFollowupQuestions` og
  `followupAutoApproveTimeoutMs`). Da er det modellens eget forslag som
  blir svaret.
- **Tak på antall kall og kostnad** (`allowedMaxRequests` og
  `allowedMaxCost`). Når taket er nådd, spør Zoo Code brukeren. Det er en
  nyttig brems, men noen må svare.
- **Nettleservinduet.** Se neste kapittel.

## Det dokumentet ikke nevner

### Én deloppgave om gangen

Beskrivelsen av `new_task` sier at verktøyet må kalles alene, og
forelderen settes til side til barnet er ferdig. Det gjelder også 3.99.
Zoo Code gir et hierarki, ikke samtidighet. Avklaringen fra Jørn 4.12
(punkt 4) nevner «parallelle deloppgaver». Det finnes ikke i Zoo Code.

Tre veier til samtidighet, ingen av dem prøvd for dette:

| Vei | Hva | Merknad |
|---|---|---|
| Roundtable hos Opper | Samme spørsmål til flere modeller samtidig | Cadifai bruker det til panelet. Det er svar på et spørsmål, ikke arbeid i filer. |
| Flere instanser av Zoo Code | Hver i sitt arbeidstre | Zoo Code har funksjoner for git-arbeidstrær (lest i koden, ikke prøvd). |
| Flere CLI-prosesser | Én prosess per deloppgave | Krever at CLI-en virker mot Opper. Se under. |

### Vi ligger to måneder bak

Cadifai kjører 3.87.100557 fra 3.10.2026, en forhåndsutgave mellom 3.86
og 3.88. Siste stabile er 3.98.3 fra 28.11.2026, og nyeste forhåndsutgave
er 3.99.100837 fra i dag. Det som betyr noe for orkestrering uten
menneske, står under. Radene er fra endringsloggen. De som er merket
«lest», er også kontrollert i koden til 3.87 og 3.99.

| Utgave | Endring | Hvorfor den betyr noe |
|---|---|---|
| 3.88 | Avviste kommandoer kan gå tilbake til modellen (lest) | Vakten kan brukes uten menneske. |
| 3.88 | Filer skrives uten kunstig ventetid | Raskere kjeder. |
| 3.90 | Gjentatte like verktøykall gir advarsel, og så stopp (lest) | Cadifai så 31 kall på fire minutter i en samtale som gikk i ring. Den samtalen var startet utenfra, og for slike slår 3.99 av advarselen. Se «IPC-sokkelen» under. |
| 3.92 | Vakten starter riktig i fjernarbeidsflater | code-server. |
| 3.96 | Ferdige oppgaver kan gjenopptas etter omstart | Robusthet. |
| 3.98.3 | Regler, modusregler og `AGENTS.md` beholdes når konteksten komprimeres | Lange kjeder mister ellers reglene sine underveis. |
| 3.98.3 | Doble verktøysvar etter et tomt svar sendes ikke lenger | Det er en av feilene `llm-vask` retter i dag. |
| 3.99 (forhåndsutgave) | `sendMessage` virker når ingen visning er åpen (lest). `resumeTask` gjorde det alt i 3.87 | Zoo Code-prosjektet arbeider selv med kjøring uten vindu. Om dette også er i 3.98.3, er ikke kontrollert. |

Kostnaden ved å oppgradere er det blanke UI-et. Cadifais tilpasninger
treffer eksakte tekster og CSS-velgere i 3.87, og må gås gjennom på nytt.

### CLI-en

Repoet til Zoo Code har `apps/cli`. Den laster utvidelsen i Node med en
etterligning av VS Code (`packages/vscode-shim`), uten editor og uten
nettleser. Lest i README-en:

- `--print` kjører én oppgave og avslutter. `--output-format stream-json`
  gir hendelsene som JSON.
- `--stdin-prompt-stream` tar flere oppdrag i samme prosess.
- `--mode` velger modus, og `-w` arbeidsmappen.
- Alt godkjennes automatisk, med mindre `--require-approval` er satt.

Forbeholdene er reelle:

- **Den er ikke utgitt av Zoo Code.** Pakken heter fortsatt
  `@roo-code/cli` (0.1.17), installasjonsskriptet peker på Roo Codes
  repo, og utgivelsene til Zoo Code har bare utvidelsen. Den må bygges
  fra kilden.
- **Den kjenner ikke OpenAI-kompatible endepunkter.** Leverandørene er
  Anthropic, OpenAI, Gemini, OpenRouter og Vercel AI Gateway. Opper nås i
  dag som OpenAI-kompatibelt endepunkt. Om en av de fem kan pekes på
  Opper, er ikke undersøkt.
- **Den vedlikeholdes.** Siste endring i mappen er fra 26.11.2026.

Virker den mot Opper, løser den problemet med nettleservinduet for alt
som ikke trenger en chat på skjermen.

### IPC-sokkelen, slik den står i koden

Avklaringen fra Jørn (punkt 4) bygger på sokkelen
`ROO_CODE_IPC_SOCKET_PATH`. Den finnes, og tar kommandoene
`StartNewTask`, `CancelTask`, `CloseTask`, `ResumeTask`, `SendMessage`,
`GetModes`, `GetModels` og `GetCommands`. Fire ting å vite:

- **`StartNewTask` er den samme funksjonen Cadifai alt bruker**
  (`startNewTask`). Sokkelen er en annen dør inn, ikke en annen motor.
- **Funksjonen ber editoren om å vise noe før oppgaven startes:** flytte
  fokus til sidestolpen, eller lukke fanene og åpne en ny. De kallene går
  til arbeidsbenken, som bor i nettleseren. Det er derfor usikkert om en
  oppgave kan startes mens ingen nettleser er koblet til. Forhåndsutgaven
  3.99 har et valg for å hoppe over fokuset. Om sokkelen bruker det, er
  ikke lest.
- **`CancelTask` ser bare sidestolpen.** Cadifai fant det samme 24.11.
- **En oppgave startet denne veien har ingen grense for feil på rad.**
  Koden setter grensen til det høyeste tallet som finnes. Det forklarer
  samtalen i Cadifai som gikk i ring. I 3.99 slår samme sted også av
  advarselen for gjentatte verktøykall. Om selve stoppen gjelder for
  slike oppgaver, er ikke lest. Den som starter oppgaver utenfra, må
  altså ha sin egen brems, slik Cadifai har med to minutter for Forklar.

### Vernet per modus er svakere enn det ser ut

- **Filmønsteret gjelder redigeringsverktøyene, ikke terminalen.** En
  modus med terminal kan skrive i hvilken som helst fil med en kommando.
  Cadifai kaller det en hjelp, ikke et vern.
- **Det ene som faktisk kan snevres inn per modus, er MCP-tjenerne**
  (`allowedMcpServers`). En modus uten terminal, med én MCP-tjener som
  bare kan kjøre testene, er måten å lage den `qa-verifier` dokumentet
  beskriver.
- **Modusen og modellen er felles for hele editoren.** En samtale i en
  annen modus etterlater modusen sin til neste samtale. Cadifai rydder
  etter hver samtale.

## Opper

Tittelen på dokumentet nevner Opper, men innholdet handler bare om Zoo
Code. Det vi vet, står i Cadifais dokumenter:

| Opper har | Status hos oss |
|---|---|
| Alle modellene bak én nøkkel, én tekst per kall | I bruk. Det er det som gjør modell per modus enkelt. |
| Roundtable: flere modeller svarer samtidig | Prøvd 25.11.2026. Modellnavnet må ha leverandøren foran. |
| Reserve-modeller per kall | Lest, ikke prøvd. |
| Tjenestenivå per kall | Cadifai bruker prioritert kø i modellnavnet (`xai:priority/…`). Feltet per kall er ikke prøvd. |
| Svar bundet til et JSON-skjema | Lest, ikke prøvd. |
| Merker på kallene, og tak på forbruket | Lest, ikke prøvd. Det er veien til forbruk per Prosjekt og per agent. |

En modellprofil i Zoo Code kan sende egne headere (`openAiHeaders`, som
Cadifai bruker) og egne felt i kallet (`openAiExtraBody`, ikke prøvd).
Det er der merker og reserve-modeller kan settes per agent.

## Hva dette betyr for Ravnkodr

Dette er forslag til planen, ikke beslutninger.

1. **Oppgrader Zoo Code før orkestreringen bygges,** til siste stabile
   utgave (3.98.3 i dag). Det som gjør arbeid uten menneske mulig, kom
   etter 3.87. Prisen er en gjennomgang av det blanke UI-et.
2. **Behold én fil som fasit for agentene.** Cadifais `agenter.json`
   lager modusene, reglene og modellprofilene. Det mønsteret holder også
   når det blir flere roller.
3. **La kode stå mellom stegene.** Rekkefølgen og kvaliteten kan ikke
   overlates til en instruks. I Cadifai kontrollerer koden hver blokk før
   neste deles ut, og feil går tilbake med meldingen fra koden.
4. **Bygg verifiseringen som MCP-verktøy, ikke som terminal.** Det er den
   eneste måten å gi en modus bare testene.
5. **Bestem hvem som svarer når kjeden stopper.** Vakten, takene og
   oppfølgingsspørsmålene ender alle hos et menneske i dag. For en Hugr
   uten menneske må det være nivået over, slik norm «organisasjon» sier.
6. **Avgjør om samtidighet trengs.** Zoo Code gir det ikke. Trengs det,
   er det et eget byggearbeid.
7. **Prøv CLI-en og sokkelen ved siden av hverandre** før veien til
   hodeløs kjøring velges.

## Må prøves

**Avklart av Jørn 4.12.2026, etter at dette ble skrevet:** hodeløs
kjøring venter til all basisfunksjonalitet er på plass. Punkt 3 og 4
utsettes.

I testrepoet `Ravnkodr/2026-12-04-Test-Prosjekt`, i denne rekkefølgen:

1. En kjede på 3.98.3: Orchestrator, Architect, Code og en modus som
   verifiserer, med hver sin modell hos Opper.
2. Vakten med `alwaysDenyUnapprovedCommands`: får modellen avvisningen,
   og går kjeden videre?
3. `StartNewTask` over sokkelen med nettleseren lukket.
4. CLI-en bygget fra kilden, mot Opper.
5. Om `llm-vask` fortsatt trengs på 3.98.3.
6. Det blanke UI-et på 3.98.3.

## Ikke gjort

- Ingenting er kjørt. Alt om utgavene etter 3.87 er lest i dag og aldri
  prøvd hos oss.
- Koden til 3.98.3 er ikke lest. Det som er lest av ny kode, er
  forhåndsutgaven 3.99.100837.
- Lenkene til tredjepart i dokumentet er ikke lest.
- Dokumentasjonen til Opper er ikke lest på nytt. Tabellen bygger på
  Cadifais lesing 24.11.2026.
- Kilden til CLI-en er ikke lest utover README-en og lista over
  leverandører.

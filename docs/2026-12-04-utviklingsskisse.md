# Ravnkodr: skisse for utviklingen

4.12.2026, Chat 1. Skissen bygger på avklaringene fra Jørn i dag
(«avklaring 1» og «avklaring 2»), RAVEN-normene, Cadifais Hugr og
gjennomgangene i denne mappen. Den er et forslag. Når Jørn har sagt ja,
føres den inn i `handover/HANDOVER.md`.

Tre ting er prøvd i dag og står merket «prøvd». Resten er lest eller
foreslått.

## Hva som bygges

Ravnkodr er én container på raven, for én bruker: Jørn. Den viser en
blank flate med chatten til Zoo Code, og over chatten en stripe der Jørn
velger Prosjekt. Et Prosjekt er én Drengr i org `Ravnkodr`: ett repo,
én container og en arbeidskopi i `~/dev/<repo>`. Ravnkodr åpner
arbeidskopien, starter Prosjektets container og stopper den forrige.
Modellene nås gjennom Opper.

Prosjektene forblir rene Drengr. Zoo Code finnes bare i Ravnkodr.

## Avklaringene som styrer

| Emne | Avklart av Jørn 4.12.2026 |
|---|---|
| Fasit | Normene gjelder. Gardr er til informasjon. |
| Hugr | Bare Ravnkodr er en Hugr (Drengr med Zoo Code og Opper). Prosjektene får ikke Zoo Code. |
| Bruker | Én instans, for Jørn. Ravnkodr skal ikke kunne kjøres av en Hugr. |
| Prosjekt | Én Drengr i org `Ravnkodr`. Ordet i UI-et er «Prosjekt». Hirdr er ikke relevant. |
| Velgeren | I chatflaten: velg blant Prosjektene i org-en, eller lag nytt. |
| Start og stopp | Ravnkodr starter, stopper, lager og sletter containere selv. Når et Prosjekt åpnes, stoppes det forrige. |
| Bygging | Lokalt på raven. |
| Arbeidskopi | Etter normen: `~/dev/<repo>`. |
| Samtaler | Rå historikk i `data/` hos Prosjektet. Sammendrag og varig historikk i Git. |
| UI | Samme blanke UI som Cadifai. Nye elementer legges til etter hvert. |
| Tilgang | Full tilgang til alt. |
| GitHub | Appen `kode15-raven-git` prøves først. |
| Secrets | Åpent. Utvikles underveis, slik at Gardr kan ta løsningen i bruk senere. |
| Hodeløs kjøring | Venter til basisfunksjonaliteten er på plass. |
| Orkestrering | Sterkere vekt på moduser og delegering enn i Cadifai. Diskuteres i planleggingen. |

## Oppbygningen

**Én container, to prosesser** (norm «container»):

- **code-server med Zoo Code** og det blanke UI-et. Utgangspunktet er
  Cadifais image for Hugren, uten det som er Cadifais eget
  (dokumentverktøy, logikkjeder, panel).
- **En tjener i Rust** (norm «stack») som eier alt Zoo Code ikke gjør:
  stripen, lista over Prosjekter, GitHub-appen og Docker. Den serverer
  stripen (Svelte) og sender resten videre til code-server, så Ravnkodr
  har én adresse. Cadifais lobby har samme deling: en tjener i Rust og
  en flate i Svelte med en stripe over chatten.

**Montert inn fra raven:**

- `~/dev` på samme sti som på verten. Det må være samme sti: når
  Ravnkodr ber Docker starte et Prosjekt, leser Docker stiene i
  Compose-fila på verten, ikke i Ravnkodrs container.
- `docker.sock`.
- Nøklene (se «Nøkler og tilgang»).

Brukeren i Cadifais image har uid 1000, det samme som `cadify` på
raven. Filene i `~/dev` får da riktig eier.

**Et Prosjekt på disk:**

| Sted | Innhold | I Git |
|---|---|---|
| `~/dev/<repo>/` | Kode, `Dockerfile`, `compose.yaml`, `README.md`, `AGENTS.md`, `handover/` | Ja |
| `~/dev/<repo>/data/zoo/` | Rå samtalehistorikk fra Zoo Code | Nei |
| `~/dev/<repo>/data/`, `.env` | Prosjektets egne data og nøkler | Nei |

**Å åpne et Prosjekt** er én handling i tjeneren:

1. Stopp containeren til Prosjektet som var åpent.
2. Klon repoet første gang, ellers hent endringer.
3. Pek Zoo Code på Prosjektets mappe og historikk, og last flaten på
   nytt.
4. Bygg og start Prosjektets container, når det har en Compose-fil.

Endringer som ikke er committet, blir stående i arbeidskopien til neste
gang.

**Cursor og Ravnkodr arbeider i samme arbeidskopi.** Zoo Code leser
`AGENTS.md` som standard (lest i 3.99), så reglene i et Prosjekt gjelder
på begge flatene.

## Etappene

Hver etappe ender i noe Jørn kan prøve.

| Etappe | Leverer | Jørn kan |
|---|---|---|
| 0. Grunnlaget prøves | Svar på fire spørsmål i en engangscontainer (se under). Ingen UI. | Lese resultatet og velge versjon. |
| 1. Én chat, ett Prosjekt | `Dockerfile` og `compose.yaml` i dette repoet. Ravnkodr åpner testprosjektet med blankt UI og chat mot Opper. Adgang bare over Tailscale. | Gi et oppdrag i chatten og se commiten på GitHub. |
| 2. Velgeren | Stripen over chatten: Prosjektene i org `Ravnkodr`, åpne og bytte. Det forrige stoppes. Chat og lokale endringer er der ved gjenåpning. | Bytte mellom to Prosjekter og fortsette der han slapp. |
| 3. Nytt og slett | Nytt Prosjekt fra en mal: repo, arbeidskopi og container. Sletting med bekreftelse. | Lage et Prosjekt fra stripen og slette det igjen. |
| 4. Agentene | Én fil som fasit for agentene, modusene og modelltrinnene. Sikkerhetsvakten og tak på forbruk. | Gi ett oppdrag og se det gå fra plan til testet kode. |
| 5. Historikken i Git | Sammendrag ved slutten av en chat, skrevet til Prosjektets repo. | Åpne et Prosjekt i Cursor og finne det som ble bestemt i Ravnkodr. |
| 6. Mer enn chatten | Elementene Jørn savner i det blanke UI-et: filer, diff, terminal, status og logg for Prosjektets container. | Se hva agenten gjorde uten å gå til GitHub. |

Senere, ikke planlagt i detalj: hodeløs kjøring, Prosjekter hos andre
eiere enn `Ravnkodr`, og Roundtable-panel.

### Etappe 0: fire spørsmål

Alle fire avgjør hvordan etappe 1 bygges, og ingen er prøvd:

1. **Virker det blanke UI-et på Zoo Code 3.98.3?** Cadifais
   tilpasninger treffer eksakte tekster og CSS-velgere i 3.87.
2. **Trengs `llm-vask`?** Normen sier at Zoo Code peker rett på Opper.
   Cadifai har en mellomstasjon som retter verktøyskjemaer og doble
   svar. 3.88 fikk en innstilling for strenge skjemaer, og 3.98.3
   rettet doble verktøysvar. Trengs den fortsatt, må den kjøre som en
   prosess i samme container.
3. **Følger historikken Prosjektet?** Zoo Code har én innstilling for
   hvor alt lagres (`customStoragePath`). Lest i 3.99: den styrer både
   samtalene og mappen med egne moduser. Historikken skal følge
   Prosjektet, mens agentene skal være de samme i alle Prosjekter. Det
   må prøves hvordan de to skilles.
4. **Starter Ravnkodr et Prosjekts container fra innsiden,** med
   `~/dev` montert på samme sti?

## Agenter og orkestrering

Forslag til diskusjon. Grunnlaget er
`2026-12-04-zoocode-orkestrering-gjennomgang.md`.

| Agent | Gjør | Modelltrinn | Verktøy |
|---|---|---|---|
| Toppen | Deler oppdraget i steg, deler dem ut og rapporterer | Sterk | Ingen. Den delegerer. |
| Arkitekt | Skriver planen | Sterk | Lese. Skrive bare Markdown. |
| Koder | Skriver koden | Middels | Lese, skrive, terminal |
| Verifiserer | Kjører Prosjektets sjekk og melder resultatet | Middels | Lese, og ett MCP-verktøy som kjører sjekken |
| Feilsøker | Finner årsaken når sjekken feiler | Sterk | Lese, skrive, terminal |
| Spør | Svarer på spørsmål om koden | Rask | Lese |

- **Én fil er fasit,** slik `agenter.json` er i Cadifai. Modusene,
  reglene og modellprofilene lages av den ved oppstart. Modellene per
  trinn står i `compose.yaml`.
- **Agentene bor i Ravnkodr, ikke i Prosjektene.** Et Prosjekt skal
  ikke få filer fra Zoo Code i repoet sitt.
- **Verifiserer har ikke terminal.** Zoo Code kan ikke gi en modus bare
  noen kommandoer. Hvert Prosjekt oppgir én sjekk-kommando, og
  Verifiserer kan bare kjøre den.
- **Koden står mellom stegene.** Toppen går ikke videre før sjekken er
  grønn. Feil går til Feilsøker med meldingen fra sjekken, høyst to
  runder, og så til Jørn.
- **Én deloppgave om gangen.** Zoo Code har ikke samtidighet.
- **Sikkerhetsvakten på,** med avvisningen sendt tilbake til modellen.
  Det krever 3.88 eller nyere.
- **Tak på antall kall og kostnad per oppdrag.** Når taket nås, spør
  Zoo Code Jørn.

Spørsmål til Jørn:

1. Snakker du bare med Toppen, slik ingeniøren gjør i Cadifai, eller
   vil du også velge agent selv?
2. Skal rekkefølgen plan, kode, sjekk gjelde alle oppdrag, eller
   avgjør Toppen når en plan trengs?
3. Hvilke modeller skal trinnene ha?

## Samtaler og historikk

- **Rå historikk** ligger i `~/dev/<repo>/data/zoo/`, utenfor Git. Den
  følger Prosjektet på raven og er der når Prosjektet åpnes igjen.
- **Sammendraget i Git** foreslås lagt der normen alt har en plass:
  `handover/` i Prosjektet. Norm «handover» sier at en chat avsluttes
  med et datert tillegg. Da leser Cursor og Ravnkodr det samme.
- **Zoo Code kan eksportere en samtale og komprimere konteksten**
  (lest i 3.99, ikke prøvd). Hva som skal til Git utover sammendraget,
  avgjøres i etappe 5, når vi har sett hva funksjonene gir.

Rå historikk i `data/` har ingen kopi utenfor raven. Norm «container»
sier at drengen selv definerer backup for lokale filer.

## Nøkler og tilgang

**GitHub.** Prøvd i dag med `kode15-raven-git`:

- Appen er installert i org `Ravnkodr` med adgang til alle repoene.
- Et token kan snevres inn til ett repo og bare innhold. Et slikt token
  fikk 403 på å opprette repo i org-en.

Forslaget bygger på det:

- **Agenten får et token for det åpne Prosjektet,** bare til å lese og
  skrive innhold. Det varer en time og hentes på nytt ved behov.
- **Tjeneren oppretter og sletter repoer,** og bare når Jørn trykker i
  stripen. Trykket er godkjenningen (norm «bestilling»).

**Full tilgang.** Med `docker.sock` er agenten i praksis root på raven.
Skillet over er da ryddighet, ikke et vern: en modell som vil, kommer
forbi. Det som faktisk bremser, er sikkerhetsvakten, takene på forbruk,
og at Ravnkodr bare nås over Tailscale. code-server kjører uten
innlogging i Cadifai, så Ravnkodr må aldri få en offentlig rute.

**Secrets.** Åpent etter avklaringen. Utgangspunkt for etappe 1:
nøklene til Opper og GitHub-appen ligger som filer i `secrets/` i
dette repoets mappe, utenfor Git, og monteres med `secrets:` i
Compose. Prøvd i dag: det virker på raven uten Swarm. Fila monteres
skrivebeskyttet fra disken, og nøkkelen står ikke i miljøet.

## Avvik og funn utenfor dette repoet

Jeg har ikke endret noe i andre repoer. Dette bør Jørn kjenne til:

- **Norm «verktøy»** sier at en Hugr kan bruke samme integrasjon som
  Ravnkodr. Avklaringen i dag sier at Ravnkodr ikke skal kunne kjøres
  av en Hugr. `HANDOVER.md` og `README.md` her sier det samme som
  normen, og rettes når skissen er godkjent.
- **Norm «bestilling»** krever committet ordre og godkjenning i et
  web-UI for å opprette og slette repoer. Ravnkodr gjør det på et trykk
  fra Jørn. Det er et avvik som bør stå i normen eller i `README.md`
  her.
- **`mint-token.sh` i `raven-platform` gir nå token for feil konto.**
  Skriptet tar den første installasjonen i lista og sier i kommentaren
  at det gjelder KODE15AS. Etter at appen ble installert i org
  `Ravnkodr`, står den først (prøvd i dag).
- **`docs/kontoer/github.md` og norm «container»** lister seks kontoer
  for appen. Org `Ravnkodr` mangler.
- **Adgang over Tailscale med navnet `ravnkodr.kode15.app`** krever
  sertifikat med DNS-01, som `web-gateway` kaller fase 2. Er den ikke
  på plass, er Tailscale Serve veien, slik Cadifai gjør for
  admin-inngangen.

## Åpent

1. **Navn på Prosjekter.** URL-regelen krever små bokstaver, og navnet
   skal være likt i GitHub, `~/dev`, Docker og URL. Testprosjektet
   `2026-12-04-Test-Prosjekt` har store bokstaver. Navnet må også være
   ledig i `~/dev`, der repoene fra alle eierne ligger side om side.
2. **Web-UI-et til et Prosjekt.** Normen gir hver Drengr
   `<drengr>.kode15.app`, med en A-post og en ruteblokk som bestilles i
   to andre repoer. Bare ett Prosjekt kjører om gangen, så Ravnkodr kan
   i stedet vise det åpne Prosjektet på én fast adresse. Forslag, ikke
   avklart.
3. **Sletting.** Hva skjer med arbeidskopien og `data/` når et Prosjekt
   slettes? Samtalene finnes bare der.
4. **Bytte midt i et oppdrag.** Skal velgeren nekte, eller avbryte
   oppdraget?
5. **Ravnkodr på Ravnkodr.** Dette repoet ligger hos KODE15AS og
   utvikles i Cursor til Ravnkodr kan åpne Prosjekter hos andre eiere.

## Ikke gjort

- Ingenting av Ravnkodr er bygget.
- Koden til Zoo Code 3.98.3 er ikke lest. Det som er lest av ny kode,
  er forhåndsutgaven 3.99.100837.
- Cadifais lobby er ikke lest i detalj. Jeg har sett oppbygningen
  (Rust og Svelte), ikke koden.

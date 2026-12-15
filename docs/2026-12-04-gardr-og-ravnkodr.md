# Gardr og Ravnkodr: muligheter og mulige konflikter

4.12.2026, Chat 1. Jørn ba om at Ravnkodr holdes opp mot
«Grunnlagsdokument for felles Gardr-arkitekturen» (versjon 1.0,
3.12.2026).

Gardr-dokumentet er holdt opp mot tre ting: avklaringene Jørn har gitt
for Ravnkodr 4.12.2026, RAVEN-normene slik de står i dag, og det Cadifai
faktisk gjør. Én ting er prøvd (Compose-secrets uten Swarm). Resten er
lest.

**Avklart av Jørn 4.12.2026:** hodeløs kjøring venter til all
basisfunksjonalitet er på plass.

## Konklusjon

Gardr gir Ravnkodr en naturlig plass: katalogen `<hirdr>/hugr/` finnes
alt i strukturen, og en instans av Ravnkodr per Hirdr løser flere ting
på én gang.

Fire av avklaringene for Ravnkodr fra i dag sier likevel noe annet enn
Gardr-dokumentet: hva et Prosjekt er, hvor samtalene bor, hva full
tilgang betyr, og hva en Hugr er. De må avgjøres før `HANDOVER.md`
skrives om.

Gardr er heller ikke i normene ennå. Ingen repo under `~/dev` på raven
nevner Gardr, Vordr eller Hirdr (søkt i Markdown- og YAML-filene), og
`/servr/gardr/` finnes ikke. Ravnkodr bygges altså mellom to
beskrivelser som ikke sier det samme.

## Mulige konflikter

### 1. Hva en Hugr er

| Kilde | Definisjon |
|---|---|
| Gardr | En spesialisert Drengr i en Hirdr, som styrer de andre drengene i hirden. Valgfri, én per Hirdr. Vordrs Hugr er noe annet: en koordinator i Rust med etcd. |
| Norm «hugr» | En drengrs autonome hjerne. Bor i drengen den tilhører. Ingen felles hugr-tjeneste. |
| Jørn i denne chatten 4.12 | Zoo Code og Opper i en Drengr gjør den til en Hugr, uansett hvilken agent som kjører. |

Dette avgjør containermodellen. Etter normen og Jørns definisjon
installeres Zoo Code i hver Drengr. Etter Gardr er det én egen Drengr i
hirden som arbeider med de andre drengene sine.

### 2. Hva et Prosjekt er

- **Gardr:** et Prosjekt er en Hirdr, altså flere Drengr. Hver Part
  eller Assy er én Drengr.
- **Jørn 4.12 (punkt 5):** et Prosjekt i Ravnkodr er én og bare én
  Drengr, i org `Ravnkodr`.

Ordet betyr da to ting. Det slår også ut i velgeren:

- Gardr, `HANDOVER.md` og norm «verktøy» sier at Jarl velger
  GitHub-eier og repo, og arbeider på tvers av hele Gardr.
- Punkt 5 sier at velgeren viser drengene i org `Ravnkodr`.

Gardr sier ikke hvordan en Hirdr vises i GitHub (en org, et prefiks
eller en liste). Det må Ravnkodr vite for å kunne vise «drengene i min
Hirdr».

### 3. Hvor samtalene bor

- **Gardr (kapittel 3):** chat-historikk og arbeidsutkast ligger i
  `data/` på serveren, ikke i Git.
- **Jørn 4.12 (punkt 2):** alle samtaler og avledet kontekst skal ligge
  på repo.

Cadifai gjør det Gardr sier: `.zoo/` ligger i arbeidstreet, men er holdt
utenfor Git.

Gardrs vei fjerner risikoen jeg pekte på tidligere i dag: en terminal
med full tilgang skriver utdata inn i samtalen, og samtalen ville gått
til GitHub. Speilingen gjør at samtalene finnes på alle nodene. Det som
går tapt, er at samtalen ikke følger repoet til Cursor eller til en
annen maskin.

En mellomvei, som forslag: rå historikk i `data/`, og det som er
avledet og verdt å beholde (beslutninger, sammendrag, handover), i Git.

### 4. Full tilgang mot Hirdr-låsen

- **Jørn 4.12 (punkt 6):** Ravnkodr må ha full tilgang til alt. Punkt 5
  sier at Ravnkodr lager nytt repo med tilhørende container.
- **Gardr (kapittel 4):** det er Vordrs koordinator som starter og
  stopper containerne i en Hirdr, og bare på den Servr som har låsen.

En container Ravnkodr starter selv gjennom `docker.sock`, står utenfor
låsen. Den blir ikke stoppet når hirden flyttes, og ikke startet på den
nye noden. Det er den tilstanden Gardr er laget for å hindre.

Gardr sier også at en prosjekt-Hugr arbeider med drengene i sin Hirdr,
mens bare Jarl arbeider på tvers. Full tilgang kan derfor ikke være en
egenskap ved Ravnkodr. Den må følge den som bruker det. Norm
«bestilling» sier hvordan: den som utfører, har ikke selv rettigheten
til den kritiske handlingen.

### 5. Bygging og kjøring

Gardr (kapittel 7) sier at imagene bygges i GitHub Actions og hentes fra
registeret, uten bygging for hånd på nodene. Et utviklingsmiljø bygger
og kjører lokalt, mange ganger om dagen. Gardr beskriver drift og har
ikke noe begrep for utvikling. Ravnkodr trenger enten et dokumentert
unntak (Gardr åpner for det for «studio-miljøer») eller en egen Hirdr
for utvikling.

### 6. Hvor arbeidskopien ligger

- **Normene «cursor» og «container»:** `~/dev/<repo>`.
- **Gardr:** `/servr/gardr/<hirdr>/<drengr>/`, med `secrets/` og
  `data/`.

En arbeidskopi med endringer som ikke er committet, er tilstand. Etter
Gardr hører den hjemme i `data/`, og bare noden som har låsen, får
skrive. Ravnkodr må altså kjøre på den Servr som holder hirden det
arbeides i. Én instans av Ravnkodr kan ikke ha filene til flere hirder
lokalt når de er varme på hver sin Servr.

Gardr sier ingenting om en Git-arbeidskopi under løpende speiling.
`rsync` kan ta `.git/` midt i en skriving.

### 7. Secrets

- **Gardr (kapittel 5):** Docker Secrets fra `secrets/`, aldri som
  miljøvariabler.
- **Norm «kontoer»:** `.env` per stack.
- **Cadifai:** `.env`, og nøkkelen til Opper går som miljøvariabel inn
  i Hugrens container og skrives i en innstillingsfil der.

Jørns kommentar i dag om Compose-secrets går samme vei som Gardr.

Prøvd i dag på raven (Docker Compose 5.5.1, uten Swarm):

- **Fila er ikke en minnefil,** slik Gardr-dokumentet sier. Den
  monteres rett fra disken, skrivebeskyttet. Minnefiler gjelder Swarm.
- **Eier og rettigheter følger fila på verten.** En fil med
  `chmod 600` kan bare leses i containeren når brukeren der har samme
  uid som eieren på verten. Cadifais Hugr kjører som uid 1000, det
  samme som `cadify` på raven.
- **Nøkkelen står ikke i miljøet** og vises ikke i `docker inspect`.

For Ravnkodr løser dette lekkasjen gjennom `env` og `docker inspect`.
Det løser ikke at en agent med terminal kan lese fila. Slik Cadifai
setter opp Zoo Code, skrives nøkkelen dessuten inn i en innstillingsfil
i containeren.

### 8. Gardr mot normene

Dette er ikke Ravnkodrs å avgjøre, men Ravnkodr treffes av det:

| Emne | Gardr | RAVEN-normene i dag |
|---|---|---|
| Orkestrering | Compose uten Swarm | Swarm er planlagt (norm «stack») |
| Katalog | `/servr/gardr/<hirdr>/<drengr>/` | `~/dev/<repo>` |
| Inngang | Caddy på hver Servr, i Vordr | Én drengr, `web-gateway` |
| Secrets | `secrets/` og Docker Secrets | `.env` |
| Compose-fil | `docker-compose.yml` | `compose.yaml` i repoene |
| Noder | Minst tre | To: raven og Ravto |
| Hugr | Egen Drengr i hirden | Bor i drengen den tilhører |

## Muligheter

1. **Ravnkodr som imaget for `<hirdr>/hugr/`.** Plassen finnes alt i
   katalogstrukturen. Én instans per Hirdr ligger på samme maskin som
   filene, følger hirden ved flytting, og oppfyller norm «hugr» (ingen
   felles tjeneste).
2. **Mandatet håndhevet av det som er montert.** En instans som bare
   har `/servr/gardr/<hirdr>/` montert, kan ikke arbeide utenfor hirden
   sin. Det er kapabilitet, ikke konvensjon.
3. **Jarls arbeid på tvers blir en inngang, ikke en egen instans.** En
   lobby viser hirdene og sender Jarl til riktig instans. Caddy med
   helsesjekk finner alt noden som er varm.
4. **Samtalene følger hirden.** I `data/` speiles de til alle nodene.
   Zoo Code kan gjenoppta en oppgave etter omstart (rettet i 3.96, ikke
   prøvd hos oss).
5. **En fast plass for nøklene.** Nøkkelen til Opper og nøkkelen til
   GitHub-appen får samme sted i hver Drengr, med relative stier.
   App-nøkkelen ligger i dag i `~/.config/github/` på raven.
6. **«Lag ny Drengr» blir én veldefinert handling:** repo, katalog og
   Compose-fil. Velgeren i Ravnkodr kan lage en ordre på nøyaktig det,
   og la Vordr starte containeren.
7. **Hirden som arbeidsmappe.** Åpner Zoo Code `/servr/gardr/<hirdr>/`,
   kan Orchestrator dele ut én deloppgave per Drengr, med en modus som
   bare får redigere i sin katalog. Filmønsteret gjelder ikke
   terminalen, så dette er en hjelp og ikke et vern. Ikke prøvd.
8. **Rekkefølgen passer.** Å vente med hodeløs kjøring koster ingenting
   i Gardr før automatisk overtakelse er bygget. Først da starter en
   Hugr på en node der ingen har en nettleser åpen.

## Må avgjøres

Av Jørn, før `HANDOVER.md` skrives om:

1. Hvilken beskrivelse gjelder for første versjon av Ravnkodr: normene
   slik de står (raven, `~/dev/<repo>`, `.env`), eller Gardr?
2. Er Ravnkodr én instans for Jarl, eller én instans per Hirdr med en
   felles inngang?
3. Hva er et Prosjekt i Ravnkodr: én Drengr (punkt 5) eller en Hirdr
   (Gardr)? Og hvordan vises en Hirdr i GitHub?
4. Samtalene: i Git (punkt 2) eller i `data/` (Gardr)?
5. Full tilgang: for Jarl alene, eller også for en Hugr? Og skal
   Ravnkodr selv starte containere, eller bestille det?

## Ikke gjort

- Cadifais grunnlagsdokument (29.11.2026), som Gardr viser til, er ikke
  lest.
- Speiling av en Git-arbeidskopi med `rsync` er ikke prøvd.
- Compose-secrets er prøvd i en engangscontainer, ikke med Zoo Code.

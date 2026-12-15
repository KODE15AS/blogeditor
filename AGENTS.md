# AGENTS.md — ravnkodr

To flater leser denne fila: Cursor, og Zoo Code når `ravnkodr` er åpnet
som Prosjekt i Ravnkodr. De tre første delene gjelder begge. De to siste
gjelder hver sin flate: les bare din egen.

## Slik jobber vi på RAVEN

Fasit er **RAVEN-normene** i `KODE15AS/raven-platform` (README «RAVEN-normer»):
handover, cursor, verktøy, kontoer, tbd, container, eksponering, rutr, stack,
lenker, web-profil, bestilling, journalføring, hugr, organisasjon, språk,
mythbusters. Følg dem; ikke gjenta dem her.

## Denne tjenesten

ravnkodr er KODE15s nettleser-IDE på Raven (Zoo Code + Opper), **sidestilt med
Cursor** som utviklingsflate (norm «verktøy»). Én **drengr**: ett repo, én
container (norm «container»). Backend/frontend og ingress følger norm «stack».

Oppbygningen: `tjener/` (Rust, axum) serverer stripen i `flate/` (Svelte 5)
på port 8500 og sender `/ide/` videre til code-server med Zoo Code i samme
container. Stripen viser samtalen til venstre (⅓) og websiden til høyre (⅔).
Stripen øverst gjelder Prosjektet. Linjen over samtalen gjelder samtalen:
ny samtale, historikken, Σ-inn og Σ-ut (`tjener/src/sigma.rs`, etappe 9
og 11). «Last opp fil» står samme sted: fila legges i `data/innboks/<prosjekt>`,
PDF og Word får en tekstutgave i Markdown, og henvisningen settes inn i
skrivefeltet (`tjener/src/innboks.rs`, etappe 14). En agent lager en Σ
om et emne når Jørn ber om det, med verktøyet `sigma` (etappe 12). `hugr/` er agentene (`agenter.json` er fasit), reglene, malen for
nye Prosjekter, det blanke UI-et og utvidelsen som utfører det stripen
ber om. Agenten som deler ut arbeidet, heter Dirigent. Kontrollør prøver
det som er bygget, på en modell fra en annen leverandør, og agentene
har en nettleser (`tjener/src/nettleser.rs`) med bildene under «Bevis»
(etappe 13).

Alt Ravnkodr har lagt rundt Zoo Code, står i
`docs/erfaringsoverforing.md`, med hvordan hver tilpasning prøves. Les
den før Zoo Code eller code-server oppgraderes, og før inn nye
tilpasninger der i samme commit som koden.

Et Prosjekt er et repo hos GitHub i en Prosjektgruppe (KODE15AS eller en av
orgene, `tjener/src/github.rs`), åpnet fra arbeidskopien i `~/dev`, den
samme som Cursor bruker. Å åpne et Prosjekt starter og stopper ingenting
som er i drift. Regelen for containeren står øverst i
`tjener/src/prosjekt.rs` og i `handover/HANDOVER.md` (etappe 8). `/web/`
går til containeren når den er startet fra Ravnkodr, over Docker-nettet
`ravnkodr_web`. Samtalene ligger i `data/samtaler/<mappe>` mens de pågår,
ikke i Prosjektets repo. Σ-ut flytter en samtale: Σ-en lagres i
`docs/sigma-historikk/` i Prosjektets repo, og samtalen slettes fra raven
når Σ-en er hos GitHub. Planene ligger i `docs/planer-fremover/`, og en
overlevering i `handover/` skrives bare når Jørn ber om det. Reglene står
i `docs/sigma-og-planer.md`, som tjeneren gir til agentene.

**Prøver må ikke røre det som er i drift.** Ravnkodr når alle repoene, og
`~/dev` er produksjon. Prøv nytt, bygg, stopp og slett bare mot
prøveprosjekter i org `Ravnkodr`.

## Oppsett og adgang

Første gang: kopier `.env.example` til `.env`. Nøklene leveres av Bitvordr
til `secrets/`: `shared/opper` (Opper) og `shared/github-kode15-raven-git`
(GitHub-appen). Ingen av dem er i Git.

Adgang: porten står bare på `127.0.0.1`. Utenfra går den gjennom Tailscale
Serve (`tailscale serve --bg --https=8445 http://127.0.0.1:8500`), og
tjeneren slipper bare inn brukerne i `RAVNKODR_BRUKERE`.

Websiden til Prosjektet som er åpent, har sin egen port, 8501
(`proxy::web_rot`), med samme adgang. Der ligger siden på roten, slik den
gjør i drift. Utenfra: `tailscale serve --bg --https=8446
http://127.0.0.1:8501`, og adressen står i `RAVNKODR_WEB_ADRESSE` i `.env`.
Knappen «Egen fane» åpner den. Uten adressen åpner knappen `/web/`.

Kall som endrer noe, og WebSocket, slipper bare inn når `Origin` er
Ravnkodrs egen adresse (`tjener/src/opphav.rs`). Et kall uten `Origin`,
for eksempel fra `curl`, går som før.

## I Cursor

- **Regler:** `~/AGENTS.md` og de delte Cursor-reglene i
  `raven-platform/.cursor/rules/` (på raven via `~/.cursor/rules`-symlink).
- **Start:** «les handover» (norm «handover»): `handover/HANDOVER.md`
  (målbildet) og siste daterte handover (tilstanden).
- **Arbeidsområde:** chatter som utvikler eller følger opp Ravnkodr, bor
  i `~/dev/ravnkodr`. Andre repoer nås med hele stier.
- **Bygg og start** avbryter samtalene som pågår i Zoo Code. Spør Jørn
  om tidspunktet når han arbeider der.

```bash
docker compose up -d --build # bygg og start (deploy)
docker compose logs -f ravnkodr # logg
curl -s https://cadify104raven.tail14de1b.ts.net:8445/healthz

(cd tjener && cargo check && cargo test) # tjeneren
(cd flate && npm install && npx svelte-check && npm run build) # stripen
node --check hugr/oppstart-extension/extension.js # utvidelsen
test/sperre.sh # sperren i terminalen, Prosjekt i drift
```

Prøver mot det kjørende Ravnkodr: `test/vindu.mjs` holder et hodeløst
nettleservindu åpent (Zoo Code arbeider bare mens et vindu er åpent), og
`test/v.sh` styrer det. Fra raven må vinduet gå gjennom Tailscale-adressen,
eller en proxy som setter `Tailscale-User-Login` på hver forespørsel.
`curl` mot `127.0.0.1:8500` fra raven får 403 på alt unntatt `/healthz`.

## I Ravnkodr (Zoo Code)

Du arbeider i Ravnkodr på Ravnkodr selv. Du kan lese, endre, committe og
pushe som i andre Prosjekter.

- **Regler:** de du har fått av Ravnkodr (`hugr/regler/` og
  `docs/sigma-og-planer.md`). Delen «I Cursor» gjelder ikke deg.
- **Start:** `handover/HANDOVER.md` (målbildet) og den nyeste Σ-en i
  `docs/sigma-historikk/`, eller siste daterte handover når den er nyere.
- **Sjekk:** `cargo`, `npm` og `node` finnes ikke i terminalen. Kompiler
  med `docker build --target tjener .` og `docker build --target flate .`
  fra roten av repoet. Det starter ingenting.
- **Bygg og start aldri Ravnkodr herfra.** En ny container avbryter
  samtalen du er i. Verktøyet `bygg` svarer nei, og terminalen avviser
  `docker compose up`. Gå ikke rundt det. Si i rapporten at koden er
  sjekket og pushet, og at Jørn må bygge fra raven.
- **Prøver:** det du har endret, kan først prøves når Jørn har bygget.
  Prøv da i et prøveprosjekt i org `Ravnkodr`, aldri i et Prosjekt i
  drift.

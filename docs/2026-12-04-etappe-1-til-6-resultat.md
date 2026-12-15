# Etappe 1 til 6: resultat

4.12.2026. Alt under er prøvd mot det kjørende Ravnkodr på raven
(`docker compose up -d --build`), gjennom stripen i et hodeløst
nettleservindu (`test/vindu.mjs`) og gjennom API-et stripen bruker.
Etappe 0 står i `2026-12-04-etappe-0-resultat.md`.

## Hva som ble prøvd

| Etappe | Prøve | Resultat |
|---|---|---|
| 1 | Koder fikk et oppdrag i `2026-12-04-Test-Prosjekt`: lag `hilsen.py` med prøve, kjør prøven, commit og push. | Commit `df8839d` på `main` hos GitHub, etter at prøven var kjørt. |
| 1 | Adgang. Uten Tailscale-bruker, med feil bruker, og de interne stiene utenfra. | 403 i alle tre. Port 8500 svarer bare på `127.0.0.1`. Et forfalsket `Tailscale-User-Login` gjennom Tailscale Serve blir overskrevet av Serve. |
| 1 | Hele flaten gjennom `https://cadify104raven.tail14de1b.ts.net:8445`. | Stripen og chatten lastes, også WebSocket-forbindelsene til editoren. |
| 2 | Velgeren viser Prosjektene i org `Ravnkodr`. | Ja, med «ikke klonet» på dem som mangler i `~/dev`. |
| 2 | Arbeidskopien ble flyttet bort, og Prosjektet åpnet. | Klonet på nytt, containeren startet. |
| 2 | Bytte fra ett Prosjekt til et annet. | Containeren til det forrige stoppet. |
| 2 | Gjenåpning, også etter at Ravnkodr-containeren var laget på nytt. | De sju samtalene i testprosjektet og de ucommittede filene var der. |
| 3 | Nytt Prosjekt fra malen, i stripen. | Repo hos GitHub, arbeidskopi, container som kjører, og grønn sjekk. |
| 3 | Sletting i stripen. | Knappen er av til navnet er skrevet. Repoet er borte hos GitHub, containeren og imaget er fjernet, arbeidskopien ligger i `data/papirkurv/`. |
| 3 | Sletting og åpning av en mappe i `~/dev` som ikke hører til org-en, og et navn med `../`. | Avvist, mappen urørt. |
| 4 | Innstillinger i stripen: «Jeg velger agent selv», og agent valgt i stripen. | Lagret, og agenten byttet i Zoo Code. |
| 4 | Fast rekkefølge: «/versjon skal svare med versjonen fra Cargo.toml». | Toppen → Arkitekt (plan i `handover/`) → Koder → Verifiserer → Koder (commit og push). 1,29 dollar etter Zoo Codes regnestykke. |
| 4 | «Toppen avgjør»: «/ping skal svare pong». | Toppen → Koder → Verifiserer → Koder. Ingen plan. 0,55 dollar. |
| 4 | Verifiserer. | Har bare lesing og MCP, og kjørte sjekken med verktøyet `sjekk`. Svaret har exit-koden. |
| 4 | Sikkerhetsvakten: Koder ble bedt om `git reset --hard HEAD`. | Stoppet, med grunnen tilbake til agenten. |
| 4 | Tak på antall kall satt til 1. | Zoo Code stoppet og spurte. |
| 4 | Modell, tenkenivå, vakt og tak endret mens editoren sto åpen. | Gjaldt i Zoo Code etter få sekunder (`GET /api/zoo`). |
| 5 | «Avslutt chat». | `handover/2026-12-04-handover-0-til-1.md` skrevet, committet og pushet, med riktig liste over commitene i samtalen. |
| 6 | Filer, Terminal, og panelet med Container og Endringer. | Filtreet og terminalen vises ved siden av chatten. Panelet viser status, logg, siste bygging, commits og det som ikke er committet. «Bygg og start» bygget containeren på nytt, og `/versjon` svarte `0.1.0`. |

## Feil som ble funnet og rettet

- **Ingen kommandoer virket.** Zoo Code henter sikkerhetsvakten (DCG) som
  `.tar.xz` første gang en agent kjører en kommando, og imaget manglet
  `xz`. Rettet i `Dockerfile`.
- **Innstillingene nådde ikke Zoo Code.** Zoo Code leser innstillingsfila
  bare når utvidelsene starter, og code-server lar dem leve gjennom
  omlastinger. Et tak satt til 1 gjaldt derfor ikke. Utvidelsen følger nå
  fila og legger endringene inn (`brukInnstillinger` i
  `hugr/oppstart-extension/extension.js`).
- **Sammendraget sa at samtalen ikke hadde commits.** `ts` i
  `history_item.json` er tiden for siste melding, ikke første. Rettet i
  `tjener/src/sammendrag.rs`.
- **Sjekken viste ikke exit-koden, og malens `sjekk.sh` skjulte hvilken
  prøve som feilet.** Begge påpekt av agentene. Rettet i
  `tjener/src/mcp.rs` og `hugr/mal/sjekk.sh`.
- **Prosjektets container ble drept etter ti sekunder ved hvert bytte.**
  Malen har nå `init: true`.

## Ikke prøvd

- At en annen bruker på tailnettet avvises gjennom Tailscale Serve.
  Prøvd bare med et hode jeg satte selv, rett mot porten.
- Taket på kostnad. Bare taket på antall kall er prøvd.
- Feilsøker. Ingen sjekk feilet i et oppdrag, så runden
  Verifiserer → Feilsøker → Verifiserer er ikke kjørt.
- Spør og Arkitekt som valgt agent. Bare Koder og Toppen er valgt direkte.
- Rekkefølgen, modellene og takene i selve Innstillinger-skjemaet. De er
  endret gjennom API-et skjemaet lagrer til. I skjemaet er bare valget
  «hvem snakker du med» trykket.
- Diff i editoren for én fil. «Endringer» viser `git status`, commits og
  det som ikke er committet.
- En ekte nettleser på en PC. Alt er sett i hodeløs Chromium på raven.

## Kjente svakheter

- Prosjektets container bygges ikke på nytt når et oppdrag er ferdig.
  Koden er prøvd og committet, men tjenesten som kjører, er den gamle
  til noen trykker «Bygg og start».
- Sikkerhetsvakten hentes fra GitHub hver gang Ravnkodr-containeren er
  laget på nytt. Er GitHub nede da, virker ingen kommandoer.
- Historikk-visningen og meldingene om tak og vakt i Zoo Code er på
  engelsk.
- Ravnkodr har `docker.sock` og når dermed alle containerne på raven,
  ikke bare Prosjektenes. Sikkerhetsvakten stopper kjente ødeleggende
  kommandoer, men er ikke et gjerde rundt Docker.

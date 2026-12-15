# AGENTS.md — blogeditor

Denne fila leses av Cursor. Agentene inne i Blogeditor (Zoo Code) leser
den ikke: de har ingen filer, og reglene deres står i `hugr/regler/`.

## Slik jobber vi på RAVEN

Fasit er **RAVEN-normene** i `KODE15AS/raven-platform` (README «RAVEN-normer»):
handover, cursor, verktøy, kontoer, tbd, container, eksponering, rutr, stack,
lenker, web-profil, bestilling, journalføring, hugr, organisasjon, språk,
mythbusters. Følg dem; ikke gjenta dem her.

## Denne tjenesten

blogeditor er editoren for blogginnleggene på kode15.no: samtalen med en
agent til venstre, innlegget til høyre. Én **drengr**, en **hugr** (norm
«hugr»): ett repo, én container (norm «container»). Den levende
beskrivelsen er `handover/HANDOVER.md`. Les den først.

Oppbygningen: `tjener/` (Rust, axum) serverer flaten i `flate/` (Svelte 5)
på port 8510 og sender `/ide/` videre til code-server med Zoo Code i samme
container. `hugr/` er agentene (`agenter.json` er fasit), reglene, det
blanke UI-et og utvidelsen som utfører det flaten ber om. Alt som er lagt
rundt Zoo Code, står i `docs/erfaringsoverforing.md`, med hvordan hver
tilpasning prøves. Les den før Zoo Code eller code-server oppgraderes.

## Grensen for agentene i Blogeditor

Dette er den viktigste regelen i repoet, og den håndheves av hva
containeren og modusene kan, ikke av hva reglene sier:

- Containeren har ikke `docker.sock`, ikke `~/dev` og ingen nøkler til
  GitHub. Bare `data/` og `secrets/opper` (skrivebeskyttet) er montert.
- Hver modus har bare gruppen `mcp` og bare MCP-tjeneren `blogeditor`
  (`tjener/src/mcp.rs`). Ingen lesing, skriving eller kommandoer. De
  innebygde modusene i Zoo Code er overstyrt med tomme (`tjener/src/hugr.rs`).
- Nøkkelen til Opper står aldri i oppsettet til Zoo Code. Zoo Code kaller
  `/intern/opper` hos tjeneren, som legger nøkkelen på (`tjener/src/proxy.rs`).
- Agentene publiserer aldri. Det finnes ikke noe verktøy for det:
  «Publiser» er en knapp for mennesket.

Et nytt verktøy for agentene legges i `mcp.rs`, og bare der. Gi aldri en
modus en annen gruppe enn `mcp`.

## WordPress

Innleggene og bildene eies av WordPress (`wordpress-kode15-no`). Blogeditor
når den bare gjennom REST-API-et over Øst-Vest (norm «rutr»), aldri
databasen.

## Flaten

Flaten følger KODE15s web-profil (norm «web-profil»,
`raven-platform/webprofil-kode15/`): bare `--k15-*`, Montserrat i
overskrifter, pilleknapper, logoen til kode15.app. Tekstene i flaten følger
skrivestilen i profilen: imperativ og kort.

## Oppsett og adgang

Første gang: kopier `.env.example` til `.env`. Nøkkelen til Opper leveres
av Bitvordr til `secrets/opper` (`shared/opper`, «Installer på Raven»).
Uten den virker editoren, men agentene svarer ikke.

```sh
docker compose up -d --build
curl -fsS http://127.0.0.1:8510/healthz
```

Flaten nås på tailnettet: `https://cadify104raven.tail14de1b.ts.net:8447/`
(`tailscale serve --bg --https=8447 http://127.0.0.1:8510`).

## Prøver

`cd tjener && cargo test` og `cd flate && npm run check && npm test`.
`test/vindu.mjs` holder et hodeløst nettleservindu mot flaten, og
`test/v.sh` styrer det. Prøver mot WordPress lager bare utkast, og sletter
dem etterpå. Ingenting publiseres i en prøve.

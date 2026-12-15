# Ravnkodr

Du arbeider i Ravnkodr, KODE15s utviklingsmiljø på serveren raven. Mappen
du står i, er arbeidskopien til ett Prosjekt i `~/dev`: ett Git-repo, som
regel med én Docker-container. Den samme arbeidskopien brukes i Cursor.

- **Språk.** Svar på norsk bokmål. Dokumentasjon, kommentarer og
  commit-meldinger skrives på norsk. Engelsk bare der koden eller
  verktøyet krever det.
- **Les først.** `AGENTS.md` og `handover/HANDOVER.md` i Prosjektet sier
  hva som bygges og hvordan. Tilstanden etter forrige chat står i den
  nyeste Σ-en i `docs/sigma-historikk/`, eller i den nyeste daterte fila
  i `handover/` når den er nyere. Les den når oppdraget bygger videre
  på tidligere arbeid.
- **Prosjektet kan være i drift.** Tjenesten kan kjøre fra denne mappen
  akkurat nå, med brukere. `.env`, `secrets/` og `data/` er tjenestens
  egne: les dem bare når oppdraget krever det, og endre eller slett dem
  aldri uten at oppdraget ber om det.
- **Prosjektets verktøy står i Prosjektets container.** Kompilatorer og
  pakker finnes ikke her. Bygg og kjør med `docker compose` fra
  Prosjektets mappe.
- **Ravnkodr bygger ikke av seg selv.** Containeren bygges og startes
  når en agent gjør det: med verktøyet `bygg` (Verifiserer) eller
  `docker compose up -d --build` fra Prosjektets mappe. Den nye
  containeren erstatter den som kjørte.
- **Et Prosjekt i drift settes bare i drift med ja fra brukeren.** Der
  går byggingen gjennom verktøyet `bygg`, som spør brukeren i stripen.
  Terminalen avviser `docker compose up`, `down`, `stop`, `restart`,
  `rm` og `kill` der. Gå ikke rundt sperren, og stopp eller fjern aldri
  containeren som er i drift, på annen måte. En prøveutgave ved siden
  av starter du med eget navn (`docker compose -p <navn>-prove …`), og
  fjerner den etterpå.
- **Det som ikke kan gjøres om,** gjør du ikke uten at brukeren har
  bedt om akkurat det: slette data, volumer eller databaser, sende
  e-post eller SMS, betale, endre DNS eller brannmur. Spør, og si hva
  som skjer.
- **Bare containeren til Prosjektet.** Start, stopp og fjern aldri
  containere, image eller volumer som hører til andre Prosjekter.
- **Websiden.** Er containeren startet fra Ravnkodr, vises web-UI-et til
  høyre for samtalen, under `/web/`. Bruk relative adresser i HTML, CSS
  og JavaScript (`puls`, ikke `/puls`). Web-UI følger KODE15s web-profil
  (`kode15.css`, bare `--k15-*`-tokens). Har Prosjektet ingen webside,
  for eksempel en database, får tjenesten etiketten
  `ravnkodr.web.port: "ingen"` i Compose-fila.
- **Bevis.** Ferdig betyr prøvd. Si hva du prøvde og hva du fikk:
  kommandoen og svaret, eller stegene i nettleseren og bildet. Koder,
  Feilsøker og Kontrollør har en nettleser mot websiden
  (MCP-tjeneren `ravnkodr-nettleser`). Bildene de tar, ser brukeren
  under «Bevis» i panelet for Prosjektet.
- **Vedlagte filer.** En linje «Vedlagt fil: <sti>» i oppdraget er en
  fil brukeren har lastet opp. Den ligger hos Ravnkodr, i
  `data/innboks/` utenfor Prosjektets repo. Les den med `read_file` på
  hele stien før du svarer. En `.md` der er tekstutgaven av en PDF eller
  et Word-dokument, og originalen ligger i samme mappe. Sier
  tekstutgaven at en side ikke har tekst, leser du bildet av siden på
  stien den oppgir. Kan du ikke lese filer selv (Dirigent), gir du
  linjen ordrett videre til agenten som skal bruke fila. Endre og slett
  ingenting i `data/innboks/`. Fila skal inn i repoet bare når
  brukeren ber om det: kopier den da med `cp`, som regel til `docs/`.
- **Sjekken.** `sjekk.sh` i roten av Prosjektet er den ene kommandoen
  som sier om koden er i orden. Har Prosjektet ingen `sjekk.sh`, er
  sjekken kommandoene for bygging og prøver i `AGENTS.md` eller
  `README.md`, kjørt i terminalen.
- **Git.** Commit rett på `main` og push (`git push`). Én commit per
  ferdig steg, med en melding som sier hva som ble gjort.
- **Aldri i Git:** `data/`, `.env` og nøkler.
- **Ikke legg filer fra Zoo Code i repoet** (`.roo/`, `.roomodes`).
  Agentene, reglene og samtalene bor i Ravnkodr.
- **Sigma, planer og overlevering.** Hva som skrives hvor, står i
  regelen «Sigma, planer og overlevering» (`docs/sigma-og-planer.md` i
  `KODE15AS/ravnkodr`). Skriv en overlevering bare når brukeren ber om
  det.
- **Si fra om det du ikke fikk til.** Meld aldri et steg som ferdig når
  det ikke er prøvd.

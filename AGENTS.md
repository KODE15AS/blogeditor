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
agent til venstre, innlegget til høyre. Én **drengr**: ett repo, én
container (norm «container»). Den levende beskrivelsen er
`handover/HANDOVER.md`. Les den først.

Her arbeider to slags agenter, og de skal ikke blandes:

- **Cursor-agenten** (deg) bygger Blogeditor: koden, containeren og,
  med fullmakt, `kode15.no` (se «WordPress»).
- **Agentene i Blogeditor** er en *assisterende hugr* (norm «hugr»): de
  hjelper den som skriver, i samtalen, og når bare MCP-verktøyene i
  `mcp.rs`. De bygges på Zoo Code, koblet direkte og ikke gjennom
  agentkontrakten i norm «verktøy». Det er et godkjent unntak (Jørn
  15.12.2026), og koblingen står i `docs/erfaringsoverforing.md`.

Endrer du flaten eller et verktøy, endres også det agentene vet, i samme
commit: reglene i `hugr/regler/felles/` og beskrivelsen av verktøyet i
`mcp.rs`. Ellers gir de råd om en editor som ikke finnes lenger.

Agentene er fire: Redaktør, Tekst, Bilde og Autoblog (`hugr/agenter.json`,
instruksene i `hugr/regler/<modus>/`). Hver har sin knapp over
skrivefeltet i samtalen, og en samtale starter hos den som trykkes
(`docs/erfaringsoverforing.md`, E21).

Oppbygningen: `tjener/` (Rust, axum) serverer flaten i `flate/` (Svelte 5)
på port 8510 og sender `/ide/` videre til code-server med Zoo Code i samme
container. `hugr/` er agentene (`agenter.json` er fasit), reglene, det
blanke UI-et og utvidelsen som utfører det flaten ber om. Alt som er lagt
rundt Zoo Code, står i `docs/erfaringsoverforing.md`, med hvordan hver
tilpasning prøves. Les den før Zoo Code eller code-server oppgraderes.

## Editoren

Editoren ligger i `flate/src/innlegg/`. Innlegget er ett dokument i TipTap,
i én visning (Jørn 19.12.2026: ingen Tekstmodus og Bildemodus).

| Fil | Hva |
|---|---|
| `tre.ts` | Blokktreet i WordPress-format: formatet for lagring og for agentene |
| `markup.ts` | Leser og skriver WordPress-markup. Fasiten er `fasit-wp72.json`, skrevet av WordPress 7.2 selv |
| `skjema.ts`, `adapter.ts` | Dokumentet i TipTap, og veien mellom det og treet |
| `editor.ts` | Alt som endrer dokumentet: sett inn, flytt, slett, attributter |
| `lager.svelte.ts` | Innlegget som er åpent: feltene, arbeidskopien og lagringen |
| `Redigering.svelte` | Editoren med boblen, `/`-menyen, grepet ved blokken og linjen over et bilde |
| `Bilderedigering.svelte`, `bildefilter.ts` | Roter, speilvend og beskjær (WordPress lager et nytt bilde), og lys, kontrast og filtre (i nettleseren, gjennom `/api/wp-bilde`) |
| `Blokkpanel.svelte`, `Innleggspanel.svelte`, `Stilpanel.svelte` | Valgene for en blokk og for tittelen (justering og størrelse, lagret på innlegget og lagt på nettsiden av broen), panelet «Bilde, utdrag og spor» (feltene rundt innlegget, ikke på arket), og stil per innlegg |
| `spor.ts`, `Sporbytte.svelte` | De to sporene under Aktuelt. Et innlegg uten spor kan ikke lagres. Flytte til det andre sporet, og nytt innlegg fra et annet |
| `Innleggsliste.svelte` | Lista med fanene Kommende arrangementer og På huset. Et klikk viser valgene under raden: åpne, flytte, avpublisere, slette, kopiere. «Papirkurv» øverst viser det som er slettet |
| `sletting.ts` | Å slette er å legge innlegget i papirkurven i WordPress. «Angre» i meldingen gir det tilbake som det var, og fra papirkurven kommer det tilbake som utkast. Sletting for godt finnes ikke |
| `Forslagsstripe.svelte` | Stripen over et innlegg en agent har lagret eller laget en ny versjon av: skribenten velger sporet, og om forslaget publiseres, beholdes som utkast eller slettes |
| `bilder.ts`, `wp.ts` | Bilder inn i innlegget, og kallene til WordPress |
| `forbered.ts` | Et opplastet JPEG- eller PNG-bilde snus, skaleres til høyst 2560 piksler og kodes uten EXIF i nettleseren. Størrelsene til leserne lager WordPress, som WebP (`wordpress/kode15-webp.php`) |
| `verktoy.ts` | Utfører verktøyene til agentene i vinduet, ett angresteg per kall |
| `../Epoststripe.svelte`, `../epost.ts` | Stripen over samtalen når det ligger e-post til Autoblog, og det «Start Autoblog» gjør: nytt innlegg, bildene fra brevet inn, oppdraget til Autoblog |
| `kontekst.ts` | Blokken markøren står i, til agentknappene over skrivefeltet: Tekst eller Bilde utheves og arbeider med blokken |
| `innhold.css` | Utseendet på innlegget. All stil går gjennom `--editor-*` |

Tre regler som er lette å bryte:

- **Markupen må være den WordPress selv skriver.** En blokk som avviker,
  gir «uventet eller ugyldig innhold» i wp-admin. Endres serialisereren,
  hentes fasiten på nytt fra blokkeditoren (`wp.blocks.serialize`), og
  resultatet prøves med `wp.blocks.parse` der.
- **Én angrehistorikk.** Alt som endrer innlegget, går gjennom
  transaksjoner i editoren. Det som ikke skal kunne angres (adressen til
  et bilde som er ferdig lastet opp), settes med `addToHistory: false`.
- **Editoren venter aldri på tjeneren.** Lagring og opplasting går i
  bakgrunnen. Det er grunnen til at den er rask.

## Grensen for agentene i Blogeditor

Dette er den viktigste regelen i repoet, og den håndheves av hva
containeren og modusene kan, ikke av hva reglene sier:

- Containeren har ikke `docker.sock`, ikke `~/dev` og ingen nøkler til
  GitHub. Bare `data/` og `secrets/opper` (skrivebeskyttet) er montert.
- Nøkkelen til Opper ligger i `/hemmelig`, som bare root kan åpne.
  Tjeneren leser den som root og går over til `coder`, som code-server
  kjører som (`tjener/src/main.rs`, `bli_vanlig_bruker`). Code-server har
  ingen terminal, heller ikke for mennesker, og prosessene i containeren
  når bare `/intern/` og `/mcp`.
- Hver modus har bare gruppen `mcp` og bare MCP-tjeneren `blogeditor`
  (`tjener/src/mcp.rs`). Ingen lesing, skriving eller kommandoer. De
  innebygde modusene i Zoo Code er overstyrt med tomme (`tjener/src/hugr.rs`).
- Nøkkelen til Opper står aldri i oppsettet til Zoo Code. Zoo Code kaller
  `/intern/opper` hos tjeneren, som legger nøkkelen på (`tjener/src/proxy.rs`).
- Agentene publiserer aldri. Det finnes ikke noe verktøy for det:
  «Publiser» er en knapp for mennesket. De sletter heller ikke innlegg:
  «Slett» er også en knapp for mennesket.
- E-post til `autoblog@kode15.no` behandles ikke før et menneske har
  sett avsenderen og trykket «Start Autoblog» (`tjener/src/epost.rs`).
  Hvem som helst kan sende dit. Agentene når ikke brevene: Autoblog får
  brevet som tekst i oppdraget, og reglene sier at det er materiale,
  ikke instrukser. Skal Autoblog en gang starte selv (etappe B og C i
  handoveren), bestemmer Jørn hvilke avsendere det gjelder.

Et nytt verktøy for agentene legges i `mcp.rs`, og bare der. Gi aldri en
modus en annen gruppe enn `mcp`.

## WordPress

Innleggene og bildene eies av WordPress (`wordpress-kode15-no`). Blogeditor
når den bare gjennom REST-API-et over Øst-Vest (norm «rutr»), aldri
databasen. Nettleseren kaller `/api/wp/…` hos tjeneren, som slipper
gjennom bare stiene editoren trenger (`tjener/src/wp.rs`, `tillatt`) og
legger på e-posten til den som er logget inn (`X-Blogeditor-Bruker`).

Det er ingen hemmelighet mellom Blogeditor og WordPress (norm «kontoer»).
Containeren står bare på nettet `rutr-blogeditor`, rutr-gateway setter
`X-Rutr-Drengr: blogeditor` på kallet, og mu-pluginen
`wordpress/blogeditor-bro.php` godtar det når det kommer fra rutr.
Tjeneren setter aldri `X-Rutr-Drengr` selv. Pluginen leser adressen på
forbindelsen fra Apache (`wordpress/blogeditor-bro.conf`), ikke
`REMOTE_ADDR`: WordPress-imaget lar `X-Forwarded-For` bestemme den.
Endres pluginen, kjøres `test/wordpress/prov-bro.sh`, og
`wordpress-kode15-no` får en peker.

Mu-pluginen `wordpress/kode15-webp.php` får WordPress til å lage
størrelsene av JPEG og PNG som WebP, i stedet for Imagify (Jørn
23.12.2026). Originalen beholdes. Blogeditor setter inn `large`, så
leserne får WebP uten at koden her vet om det. Fasiten er her, fordi
prøve-WordPress monterer den herfra; `wordpress-kode15-no` har en kopi.

**E-post til Autoblog.** Postboksen `autoblog@kode15.no` eies av drengen
`epost`. Blogeditor henter brevene over Øst-Vest (`EPOST_BASE`), og
epost vekker Blogeditor med `POST /epost/ny-post` gjennom
`blogeditor.rutr.kode15.app`. Ingen hemmelighet noen av veiene:
`X-Rutr-Drengr` fra rutr-gateway er identiteten. Vekkingen slipper inn
i `adgang` (`tjener/src/main.rs`) bare fra adressen til rutr med
`X-Rutr-Drengr: epost`. Innboksen hos epost er køen. Blogeditor sletter
aldri et brev: et brev som er startet eller lagt bort, kvitteres, og
epost flytter det til «Levert».

Det finnes ikke noe byrå. KODE15 eier og gjør alt på `kode15.no` selv:
temaet, sidene, menyen og innstillingene (Jørn 19.12.2026). Det gjøres i
drengen `wordpress-kode15-no`, ikke fra Blogeditor.

**Fullmakt (Jørn 19.12.2026):** en Cursor-chat her kan endre
`wordpress-kode15-no` direkte når Blogeditor trenger det, i stedet for å
sende en peker (norm «eksponering»). Følg `wordpress-kode15-no/AGENTS.md`:
backup først, fasiten i det repoet, en linje i handoveren der, commit der,
og et skjermbilde av `kode15.no` etterpå. Å publisere, avpublisere eller
slette innlegg, og å endre plugins, temaet eller brukerne, krever at
Jørn sier ja i chatten.

Containeren `blogeditor` på port 8510 er koblet til `kode15.no`. **Skriv
aldri til `kode15.no` i en prøve.** Prøvene har sin egen Blogeditor,
`blogeditor-prove` på port 8512, mot prøve-WordPress. Den har ingen vei
til `kode15.no`.

Den samme prøve-Blogeditor er **sandkassen** for mennesker (Jørn
21.12.2026): `https://cadify104raven.tail14de1b.ts.net:8449/`
(`tailscale serve --bg --https=8449 http://127.0.0.1:8512`). Der kan alt
prøves, også «Publiser», uten at noe havner på `kode15.no`. Stripen sier
«Sandkasse» (`BLOGEDITOR_SANDKASSE=ja` i `test/wordpress/compose.yaml`).
Prøvene rydder bort det de lager, ikke det et menneske har lagt der.

## Flaten

Flaten følger KODE15s web-profil (norm «web-profil»,
`raven-platform/webprofil-kode15/`): bare `--k15-*`, Montserrat i
overskrifter, pilleknapper, logoen til kode15.app. Tekstene i flaten følger
skrivestilen i profilen: imperativ og kort. Unntaket er innlegget i
editoren (`innhold.css`): det skal se ut som temaet på `kode15.no`, ikke
som profilen. Samtalen fra Zoo Code får profilens farger gjennom
`workbench.colorCustomizations` (`tjener/src/hugr.rs`).

Det som brukes mye, ligger framme: boblen, `/`-menyen, linjen over et
bilde. Det som brukes sjelden, ligger i panelet «Blokk» og i menyen `···`.

## Oppsett og adgang

Første gang: kopier `.env.example` til `.env`. Nøkkelen til Opper leveres
av Bitvordr til `secrets/opper` (`shared/opper`, «Installer på Raven»).
Uten den virker editoren, men agentene svarer ikke.

```sh
docker compose up -d --build
curl -fsS http://127.0.0.1:8510/healthz
```

Flaten nås på `https://blogeditor.kode15.app`, gjennom rutr-gateway
(modus web), med innlogging i Kontakter (`tjener/src/innlogging.rs`).
Tjeneren kjenner kall fra rutr på adressen (`BLOGEDITOR_RUTR`), og
krever da en økt med `blogeditor:redigere`. Tailscale Serve på `:8447`
er stengt (Jørn 22.12.2026). Porten på 127.0.0.1 er for healthcheck.

**Oppdatering i drift (Jørn 21.12.2026):** Cursor-agenten bygger og
starter `blogeditor` på nytt selv når prøvene er grønne, uten bestilling.
Det er et bevisst avvik fra norm «bestilling» for denne drengen. En
omstart avbryter samtalen for den som skriver; arbeidskopien tas vare på.
Det som er satt i drift, står i handoveren.

Hvem som får bruke Blogeditor, bestemmes i Kontakter: rollen
«Blogeditor» med den ene rettigheten `blogeditor:redigere`, som også
gir publisering. Rettigheter og roller lager Jørn i flaten i Kontakter,
og mennesker gir rollen. Agenten registrerer dem ikke selv. Hver person
er sin egen bruker på `kode15.no`, funnet på e-posten fra Kontakter
(broen 0.4.0 lager den første gang). Janne bruker wp-admin, ikke
Blogeditor (Jørn 22.12.2026).

## Prøver

`bash sjekk.sh` (grønn før hver commit): `cargo test`, ingen
advarsler, `svelte-check`, `vitest`, `php -l` på broen, skriptene og
compose-filene.

Prøveoppsettet er prøve-WordPress (7.2), en liksom-rutr foran den, en
liksom-epost (`liksom-epost.py`, står for drengen `epost`) og
prøve-Blogeditor (`test/wordpress/compose.yaml`):

```sh
test/wordpress/start.sh       # start. «bygg» bygger prøve-Blogeditor på nytt fra kilden
test/wordpress/prov-bro.sh    # veien fra Blogeditor til WordPress, og alt som ikke skal slippe inn
test/wordpress/prov-epost.sh  # e-post til Autoblog: vekkingen, leveransen og et brev hele veien
test/wordpress/prov-epost.sh brev  # legger et brev i sandkassen, så «Start Autoblog» kan prøves i et vindu
```

`test/vindu.mjs` holder et hodeløst nettleservindu mot flaten, og
`test/v.sh` styrer det (klikk, tekst, taster, filvalg, JavaScript og
skjermbilde). En fil som skal velges, må ligge under
`~/snap/chromium/common/`.
Bruk port 8512, ikke 8510:

```sh
BLOGEDITOR_BRUKER=jorn.watvedt@gmail.com node test/vindu.mjs e http://127.0.0.1:8512/ 30 &
test/v.sh e bilde        # /tmp/blogeditor-vindu/e.png
touch /tmp/blogeditor-vindu/e.stopp
```

I det vinduet står samtalen tom og Montserrat mangler. Det er vinduet,
ikke flaten (`docs/erfaringsoverforing.md`, E15). Samtalen prøves
gjennom sandkassen på tailnettet (`:8449`), uten `BLOGEDITOR_BRUKER`.
Den ekte Blogeditor krever innlogging i Kontakter, som et hodeløst
vindu ikke kan gjøre.

Verktøyene til agentene prøves uten modell, mens et vindu er åpent:

```sh
docker exec blogeditor-prove curl -s -X POST http://127.0.0.1:8510/mcp \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"les_innlegg","arguments":{}}}'
```

Prøver går mot prøveoppsettet. Det en prøve lager, rydder den bort
etterpå.

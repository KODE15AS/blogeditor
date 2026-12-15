# HANDOVER — blogeditor

Levende spesifikasjon for blogeditor (norm «handover»). Hvert punkt hukes av
når det er levert og prøvd. Når alt er levert, *er* dette
prosjektdokumentasjonen.

Grunnlaget er konseptet fra Jørn i
[`docs/2026-12-15-konsept-dual-mode-editor.md`](../docs/2026-12-15-konsept-dual-mode-editor.md)
og avklaringene i chat 0 den 15.12.2026, etter en grilling av konseptet.
Ingenting er bygget ennå.

## Hva blogeditor er

En editor for blogginnleggene på `kode15.no`, med agenter som hjelper
skribenten. Samtalen med agentene står til venstre, og editoren står fast
til høyre. Editoren har to visninger av samme innlegg: **Tekstmodus** for
sammenhengende skriving og **Bildemodus** for komposisjon med bilder.
Innlegget lagres som WordPress-blokker og publiseres på drengen
`wordpress-kode15-no`.

Blogeditor er en hugr: en drengr med Zoo Code og Opper i containeren. Den
starter som en eksakt kopi av `ravnkodr` og bygges om derfra. Forskjellen
fra Ravnkodr er hva agentene får gjøre. I Ravnkodr bygger de programvare. I
blogeditor rører de aldri programmet. De hjelper brukeren med innholdet,
gjennom verktøyene editoren gir dem.

## Avklart (Jørn 15.12.2026)

| Emne | Avklaring |
|---|---|
| Fasit | Normene gjelder. Konseptet er utgangspunktet, og denne fila er spesifikasjonen. |
| Opphav | Eksakt kopi av `ravnkodr`, så ombygging. Blogeditor er en permanent editor, ikke en velger av Prosjekter. |
| Agentene | Rører aldri programmet. De hjelper bare brukerne som lager innhold, med verktøyene i blogeditor. |
| Agentflaten | Zoo Code i containeren, som i Ravnkodr. Agentene får bare MCP-verktøy: ingen filer og ingen terminal. Dette er et avtalt unntak fra norm «verktøy», som ellers gir ikke-tekniske brukere en egen flate bak en agentkontrakt. |
| Database | Ingen. WordPress er fasit for innlegg og media. Arbeidstilstanden ligger i filer hos blogeditor. `wordpress_kode15` røres aldri direkte (norm «stack»). |
| Editor-motor | Én motor, TipTap gjennom Edra, med to visninger. Kortene i Bildemodus prøves en halv dag før Bildemodus bygges. Editor.js er reserven for Bildemodus hvis prøven ikke holder. |
| Angre | Skal virke allerede i første utgave. |
| Omfang | Bare innlegg. WordPress har ingen blogg i dag, så alt lages i blogeditor, og det finnes ingen ukjente blokker. Sidene på `kode15.no` røres ikke. |
| Brukere | Alle som er logget inn i Kontakter som super admin. Kan endres senere. |
| Tilgang | Kun Tailscale først, med innlogging via Kontakter. Åpent nett senere, etter peker til `sikkerhetssjef`. |
| Publisering | Agentene lagrer bare utkast. Et menneske publiserer, med en knapp. |
| Stil | Standarden hentes fra WordPress-temaet, som byrået eier. Innstillingene i blogeditor kan overstyre standarden, og overstyringen kan være ulik fra ett innlegg til det neste. |

Tre ting i konseptet er endret av dette: Editor.js er ikke lenger motoren
for Bildemodus, «lagring til JSON/DB» er lagring uten database, og Settings
UI styrer ikke temaet på `kode15.no`.

## Slik henger det sammen

Dette er forslaget fra chat 0. Det er ikke prøvd, og hver etappe retter det
som ikke holder.

- **Flaten** er delt som i Ravnkodr: samtalen ⅓ til venstre og editoren ⅔
  til høyre. Editoren er en del av `flate/` (Svelte 5 og TypeScript) og
  erstatter websiden til Prosjektet. Blogeditors egne flater følger KODE15
  web-profil. Tailwind brukes ikke (norm «stack»).
- **Innlegget lever i nettleseren** mens det redigeres, som ett dokument i
  TipTap. Tekstmodus og Bildemodus er to utseender på det samme dokumentet,
  så markøren, markeringen og angrehistorikken overlever et bytte.
- **Blokktreet** i WordPress-format (`core/paragraph`, `core/heading`,
  `core/image`, `core/gallery`, `core/quote`) er formatet for lagring og for
  agentene. Én adapter går mellom dokumentet og treet, og én parser og én
  serialiserer går mellom treet og WordPress-markup.
- **Agentene når innlegget gjennom vinduet.** Tjeneren har en MCP-tjener,
  `blogeditor`. Et verktøykall går over WebSocket til vinduet som er åpent,
  som gjør endringen i editoren og svarer. Zoo Code arbeider uansett bare
  mens et vindu er åpent, så innlegget trenger ikke en kopi på tjeneren.
  Følgen er én bruker om gangen.
- **Lagring** går fra nettleseren til tjeneren, som kaller WordPress over
  Øst-Vest: `http://wordpress-kode15-no.rutr.kode15.app/wp-json/wp/v2/…`
  (norm «rutr»). Nettleseren snakker aldri med WordPress selv.
- **Nettet** er `rutr-blogeditor`, ett nett per drengr som norm «rutr» sier.
- **Containeren** har ikke `docker.sock`, ikke `~/dev` og ingen nøkkel til
  GitHub. Den har nøkkelen til Opper, og ingenting annet hemmelig.

## Etappene

### Etappe 0: kopien av Ravnkodr

- [ ] Eksakt kopi av `ravnkodr` ved `251e1b9` i én commit, uten endringer.
      Commit-meldingen navngir SHA-en.
- [ ] Ut av kopien: `docker.sock`, `~/dev`, GitHub-appen og nøkkelen,
      velgeren av Prosjekter, `bygg` og `sjekk`, malen for nye Prosjekter og
      sperren i terminalen.
- [ ] Navnet er `blogeditor` i kode, image, container og innstillinger.
- [ ] Alle agentene har bare gruppen `mcp`. Arbeidsmappen til Zoo Code er
      tom.
- [ ] `shared/opper` er levert av Bitvordr til `secrets/` (Jørn).
- [ ] Oppe på egen port bak Tailscale Serve, bare for Jørns
      Tailscale-bruker, som Ravnkodr i dag. En samtale mot Opper virker.
      Til høyre står en tom flate.
- [ ] `docs/erfaringsoverforing.md` følger med og føres videre. Den er
      veien for rettelser mellom Ravnkodr og blogeditor.
- [ ] `README.md` med «Lenker» og `AGENTS.md` for blogeditor.

Ferdig når: en agent som blir bedt om å lese en fil eller kjøre en
kommando, ikke har verktøyet til det, og `docker inspect` viser at
containeren verken har `docker.sock` eller `~/dev`.

### Etappe 1: blokktreet og WordPress-markup

- [ ] Typene for treet: `id`, `name` og `attributes` for de fem blokkene,
      med `align`, `sizeSlug` og media-`id` som i WordPress.
- [ ] Parseren: `@wordpress/block-serialization-default-parser` gir
      rammene. Det som ligger i HTML-en og ikke i kommentaren (`url`, `alt`,
      `caption`, teksten i en overskrift), hentes ut per blokk.
- [ ] Serialisereren skriver markup som WordPress godtar uten rettelser.
- [ ] Et innlegg med en blokk treet ikke kjenner, åpnes ikke for
      redigering. Det skal ikke finnes, men da ødelegges det heller ikke.

Ferdig når: en samling innlegg går fra markup til tre og tilbake uten
endring, og WordPress' egen validering (`@wordpress/blocks`, bare i
testene) godtar hver blokk serialisereren lager. Prøvene skriver ikke til
`kode15.no`.

### Etappe 2: Tekstmodus

- [ ] Sammenhengende skriving med boblemeny ved markering og
      `/`-kommandoer. Bilder vises i teksten med en liten verktøylinje.
- [ ] Adapteren mellom dokumentet og treet er tapsfri for de fem blokkene
      og for fet, kursiv og lenker.
- [ ] **Angre og gjør om** (Ctrl+Z og Ctrl+Y) fra første utgave.

Ferdig når: et innlegg skrevet i Tekstmodus gir samme tre etter lagring og
ny åpning, og hver endring kan angres.

### Etappe 3: Bildemodus

- [ ] **Prøven først, en halv dag:** dra et kort til en ny plass, beskjær
      et bilde, og legg et bilde til venstre med tekst rundt. Holder det
      ikke, avgjør Jørn om Editor.js skal brukes for Bildemodus.
- [ ] Adskilte kort med dra-og-slipp.
- [ ] Bildestørrelse, beskjæring, justering mot tekst og bildetekst.
- [ ] Galleri.
- [ ] Bytte mellom modusene uten sidelasting. Markøren står der den sto.
- [ ] Én angrehistorikk for begge modusene.

Ferdig når: en endring gjort i Bildemodus kan angres i Tekstmodus, og
omvendt.

### Etappe 4: WordPress

- [ ] Øst-Vest-ruten til `wordpress-kode15-no` er bestilt og virker (se
      «Hos andre drenger»).
- [ ] Liste over innleggene, åpne, og lagre som utkast.
- [ ] Bilder lastes opp til `/wp-json/wp/v2/media`. `id` og adressene for
      størrelsene settes i bildeblokken.
- [ ] Knappen «Publiser», bare for mennesker, med spørsmålet «Er du
      sikker?».
- [ ] Innlegget åpnes i blokkeditoren i wp-admin uten meldingen om uventet
      eller ugyldig innhold.

Ferdig når: et innlegg med alle de fem blokkene er skrevet i blogeditor,
lagret som utkast, publisert av Jørn og lest på `kode15.no`.

### Etappe 5: agentene

- [ ] MCP-tjeneren `blogeditor` med verktøy for å lese innlegget, sette
      inn, endre, flytte og slette en blokk, og lagre som utkast. Det finnes
      ikke noe verktøy for å publisere.
- [ ] En endring fra en agent er ett steg i angrehistorikken.
- [ ] Roller for innhold i stedet for Koder, Verifiserer og Feilsøker.
      Forslag: Redaktør (deler ut), Skribent, Språkvask og Kontrollør (på en
      modell fra en annen leverandør).
- [ ] Skrivestilen agentene følger, er gitt som regel.
- [ ] «Last opp fil» fra Ravnkodr beholdes: et dokument i innboksen kan bli
      et innlegg.

Ferdig når: «skriv et innlegg av dette dokumentet» gir et utkast i
editoren som brukeren kan angre, og tiden og kostnaden er målt.

### Etappe 6: stil og innstillinger

- [ ] Editoren viser innlegget med stilen fra WordPress-temaet. All stil i
      editoren går gjennom `--editor-*` på roten, uten faste verdier i
      komponentene.
- [ ] Innstillingene endrer variablene mens man ser på, likt i begge
      modusene.
- [ ] En overstyring gjelder ett innlegg og følger innlegget til den
      publiserte siden. Forslag: den skrives i markupen med WordPress' egne
      stilattributter, så ingenting skyves inn i temaet.

Ferdig når: to innlegg med ulik overstyring ser ut på `kode15.no` som de
gjør i editoren, og et innlegg uten overstyring ser ut som temaet.

### Etappe 7: innlogging og navn

- [ ] Rettigheten `blogeditor:bruk` og den offentlige klienten
      `blogeditor` er registrert i Kontakter
      (`kontakter/docs/koble-til-kontakter.md`).
- [ ] Innlogging med OIDC. Hver sti krever gyldig økt før code-server ser
      den.
- [ ] `https://blogeditor.kode15.app` i modus «Kun Tailscale». Tailscale
      Serve tas bort.

Ferdig når: en super admin kommer inn med innloggingen fra Kontakter, og
en innlogget person uten rettigheten gjør det ikke.

## Hos andre drenger

Ingen drengr endrer en annens fasit. Behovene meldes som pekere i
eier-repoet når etappen starter. Bare pekeren til Kontakter er sendt.

| Drengr | Hva blogeditor trenger | Etappe |
|---|---|---|
| `bitvordr` | `shared/opper` levert til `blogeditor/secrets/` (Jørn) | 0 |
| `rutr-gateway` | Oppføring i drengregisteret og nettet `rutr-blogeditor`. Øst-Vest-rute hos `wordpress-kode15-no` for `/wp-json/*` med `brukes_av: [blogeditor]` | 4 |
| `wordpress-kode15-no` | Over på eget nett `rutr-wordpress-kode15-no` (åpent punkt der fra før). En måte å kjenne igjen blogeditor på uten token | 4 |
| `kontakter` | Rollen «Super admin» må kunne få rettigheter fra andre drenger. Peker sendt 15.12.2026: `kontakter/handover/2026-12-15-peker-fra-blogeditor-super-admin-rettigheter.md` | 7 |
| `deploi-dns` | A-post `blogeditor.kode15.app` til Tailscale-adressen (ordre) | 7 |
| `rutr-gateway` | Nord-Sør `blogeditor.kode15.app` i modus `tailscale`, med sertifikat over DNS-01 | 7 |
| `sikkerhetssjef` | Peker før blogeditor åpnes på åpent nett | senere |

## Åpent

Avgjøres av Jørn når etappen kommer:

- **Lister** (`core/list`) står ikke i konseptet. Skal de med?
- **Feltene rundt innlegget:** fremhevet bilde, kategori, stikkord, utdrag,
  adresse og publiseringstid står ikke i konseptet.
- **Forfatteren.** Hvem står som forfatter i WordPress, og hvordan kobles
  en person i Kontakter til en bruker der?
- **Blogeditor mot WordPress uten token.** WordPress kjenner ikke
  `X-Rutr-Drengr`. Forslag: en liten mu-plugin i `wordpress-kode15-no` som
  stoler på headeren fra rutr. Alternativet er et Application Password, som
  er en ny intern hemmelighet (norm «kontoer»).
- **Prøver mot WordPress.** `kode15.no` er i drift. Forslag: en egen
  WordPress for prøvene, startet og fjernet av prøven.
- **Beskjæring:** et nytt bilde i WordPress, eller bare et utsnitt i
  visningen?
- **Σ.** Ravnkodr skriver Σ-ene i Prosjektets repo. Blogeditor har ikke noe
  repo for innhold. Forslag: Σ tas ut i første utgave.
- **Hvor innleggene vises på `kode15.no`.** I dag finnes ett innlegg, «Hei,
  verden!», og `blog_public=0`. Siden som lister innleggene, eier byrået.

Funnet under grillen, ikke løst:

- **Terminalen i code-server.** Brukerne er super admin i dag. Før flere
  slipper inn, må det være vist at en bruker ikke kan åpne en terminal i
  containeren eller lese nøkkelen til Opper.
- **Nettet.** Pekeren i `ravnkodr/handover/` fra 14.12.2026 sier at det
  ikke skal være eget nett per drengr. Norm «rutr» og `rutr-gateway` sier
  ett nett per drengr. Blogeditor følger normen.
- **Norm «verktøy»** nevner ikke unntaket for blogeditor. Jørn avgjør om
  normen skal endres i `raven-platform`.
- **Fart.** README sier «hurtig generering». Ravnkodr har treg Dirigent
  som åpent punkt. Modell og tenkenivå per rolle velges i etappe 5, med
  måling.

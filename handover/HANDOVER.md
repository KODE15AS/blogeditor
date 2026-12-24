# HANDOVER — blogeditor

Levende spesifikasjon for blogeditor (norm «handover»). Hvert punkt hukes av
når det er levert og prøvd. Når alt er levert, *er* dette
prosjektdokumentasjonen.

Grunnlaget er konseptet fra Jørn i
[`docs/2026-12-15-konsept-dual-mode-editor.md`](../docs/2026-12-15-konsept-dual-mode-editor.md)
og avklaringene i chat 0 den 15.12.2026, etter en grilling av konseptet.

**Tilstanden 15.12.2026:** etappe 0 til 6 er bygget i chat 0, og prøvd
mot en egen prøve-WordPress (7.2) på raven. Tre ting gjenstår før
Blogeditor er i bruk: nøkkelen til Opper (agentene har ikke svart
ennå), koblingen til `kode15.no`, og innlogging gjennom Kontakter
(etappe 7). De står under «Det som gjenstår» nederst.

**Tilstanden 22.12.2026:** Blogeditor er på åpent nett,
`https://blogeditor.kode15.app`, med innlogging gjennom Kontakter
(etappe 7, levert og prøvd i drift). Rollen «Blogeditor» med
`blogeditor:redigere` slipper inn, og den gir alt, også å publisere.
Hver person skriver som sin egen bruker på `kode15.no`. Tailscale Serve
på `:8447` er stengt. Janne bruker wp-admin, ikke Blogeditor
(Jørn 22.12).

**Tittelen, 23.12.2026:** Jørn savnet valgene for tittelen i panelet
«Blokk». Med markøren i tittelen viser panelet nå justering (venstre,
midt, høyre) og størrelse (32, 40, temaet, 56, 64 px). Valgene er
attributter på tittelen i editoren, så de kan angres. I WordPress
lagres de på innlegget (`blogeditor_tittel_justering`,
`blogeditor_tittel_storrelse`), og broen 0.5.0 legger dem på tittelen
på siden for innlegget. Størrelsen gjelder stor skjerm, og blir to
tredjedeler på nettbrett og mobil, som i Sydney. Kortene på `/aktuelt/`
følger temaet. Prøvd i prøveoppsettet med Sydney kopiert inn: lagret
gjennom Blogeditor, feltene står på innlegget, og siden får 56 px og
midtstilt, etter Sydneys egen regel. `prov-bro.sh` holdt.

**Fire agenter, 23.12.2026:** Redaktør, Tekst, Bilde og Dirigent
erstatter Redaktør, Skribent, Språkvask og Kontrollør, med instruksene
Jørn skrev (`hugr/regler/<modus>/`). Hver agent har en knapp over
skrivefeltet i samtalen, der «Start New Task» sto. En samtale starter
hos agenten som trykkes, og uten en samtale i gang sendes ingenting
før det. Står markøren i tekst (også tittelen), har Tekst en uthevet
ramme, og i et bilde Bilde. Oppdraget fra den knappen gjelder da
blokken. Tekst og Dirigent bruker Claude Opus, Redaktør GPT (en annen
produsent enn Tekst), og Bilde Claude Sonnet. Nye verktøy: `se_bilde`
(agenten ser bildet i 1024 px), `rediger_bilde` (det bildeverktøyet
gjør, ett angresteg) og `ny_versjon` (Dirigent arbeider i en kopi, og
originalen står urørt). Valget av agent i linjen over samtalen og
«Hvem snakker du med?» i Innstillinger er tatt ut. Omskrivingen ved
sporbytte går til Tekst. Prøvd i sandkassen: Enter uten agent sender
ingenting, Tekst satte tittelen, Bilde ble uthevet i et bilde,
`se_bilde` og `rediger_bilde` gjennom MCP, `ny_versjon`, og Dirigent
ga arbeid til Tekst med `new_task` og kontrollerte det. Ikke bygget:
Dirigent på e-post, og at Bilde lager bilder. Satt i drift 23.12.2026 kl. 19.40
(`blogeditor`, `healthz` ok). Ikke prøvd i drift med en modell ennå.

**Innstillinger, 24.12.2026:** Fanen Valg er borte. Under Agenter står
de fire agentene, og hver har sin egen modell og sitt eget tenkenivå i
en nedtrekksliste. Takene står under dem. Trinnene er ett per agent, med
modusen som navn, og valgene fra de gamle trinnene er tatt med (`fra` i
`agenter.json`).

**Valgt agent og Autoblog, 24.12.2026:** Med konteksten kunne Jørn
ikke lenger nå Redaktør og Dirigent. Nå er én agent valgt (rammen), og
Enter sender til den. Markøren velger Tekst eller Bilde som før, og et
trykk på en knapp velger den agenten. Med tekst i feltet sender trykket
teksten dit. Er samtalen i ruten hos den valgte, svarer Enter i den
samtalen, og ellers starter en ny. Dirigent heter Autoblog (modusen
`autoblog`), fordi den skal bli en automatisk bloggskaper, i etapper.

**Den siste blokken, 24.12.2026:** Jørn fant at konteksten for Tekst og
Bilde ikke kunne brukes: for å skrive oppdraget må markøren ut av
innlegget. Nå følger konteksten markøren bare mens editoren har fokus,
og den siste blokken som ble valgt, står når man skriver i samtalen. En
linje under knappene sier hvilken blokk det er. Prøvd i sandkassen, og
satt i drift 24.12.2026 kl. 09.20 (`healthz` ok).

**E-post til Autoblog, etappe A, 24.12.2026:** Materiale sendt til
`autoblog@kode15.no` skal bli et utkast, uten at Jørn skriver oppdraget
selv. Målet er at Autoblog arbeider uten vindu (etappe C). Zoo Code og
innlegget lever i vinduet i dag, så det bygges i etapper (Jørn 24.12).
Etappe A er bygget: brevet venter i en stripe øverst i ruten med
samtalen. Et klikk viser avsender, emne, teksten og vedleggene. «Start
Autoblog» lager et nytt innlegg i sporet som er valgt, laster bildene
fra brevet opp og setter dem inn, og gir Autoblog brevet som oppdrag i
en ny samtale. «Legg bort» flytter brevet til «Levert» uten å starte
noe. Ingenting behandles før et menneske har sett avsenderen: hvem som
helst kan sende e-post til adressen.

Brevene eies av drengen `epost`. Blogeditor når dem over Øst-Vest uten
hemmelighet (`tjener/src/epost.rs`): epost kjenner Blogeditor på
`X-Rutr-Drengr`, og Blogeditor kjenner vekkingen fra epost
(`POST /epost/ny-post`) på samme måte. Innboksen hos epost er køen, og
Blogeditor leser den når den vekkes, ved oppstart og hvert tiende
minutt. Hvem som startet eller la bort hvilket brev, står i
`data/epost-logg.jsonl`.

**Postboksen er i drift (24.12 kl. 13.36).** Jørn lagret et nytt
passord i Bitvordr, epost logger inn hos STW og vekket Blogeditor, og
Blogeditor leste de to brevene Jørn hadde sendt («2 brev venter på
Autoblog»). Kl. 13.39 startet Jørn Autoblog på det ene, og utkastet
ble lagret tre minutter senere. Se «Det som gjenstår».

**Tilstanden 19.12.2026:** Blogeditor er koblet til `kode15.no` over
Øst-Vest, uten hemmelighet mot WordPress (Jørn 19.12). Containeren står
på nettet `rutr-blogeditor`, og lesing som Jørns bruker på `kode15.no`
og skriving dit er prøvd. Prøvene har fått sin egen Blogeditor mot
prøve-WordPress. Nøkkelen til Opper er levert, og Jørn har prøvd en
samtale med en agent, som virket. Etter prøven ligger utkastet «Test av
ny blog bilde ai» (ID 354) på `kode15.no`; det er Jørns. Innlogging
gjennom Kontakter gjenstår.

**Ny vurdering 19.12.2026, kl. 16:** samtalen Jørn prøvde, viste at Zoo
Code regnet kostnaden som 0. Det er rettet (se «Prøvd, og hvordan»).
Den viste også at agenten ikke kjenner editoren, og at det fremhevede
bildet ikke kan beskjæres (se «Kjent, ikke løst»). Innloggingen får en
egen rolle i Kontakter (etappe 7).

**Én visning, 19.12.2026, kl. 17:** Jørn bestemte at editoren skal ha
én visning, ikke Tekstmodus og Bildemodus. Grepene for å flytte blokker
står nå ved blokken musen er over, og bilder redigeres i et eget
bildeverktøy: roter, speilvend og beskjær, også det fremhevede bildet.
Lys, kontrast, metning og filtre er bygget inn i det samme verktøyet,
uten Filerobot (Jørn 19.12, se «Avgjort under bygging»).

## Hva blogeditor er

En editor for blogginnleggene på `kode15.no`, med agenter som hjelper
skribenten. Samtalen med agentene står til venstre, og editoren står fast
til høyre. Editoren har én visning, der teksten skrives og blokkene og
bildene ordnes. Innlegget lagres som WordPress-blokker og publiseres på drengen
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
| Editor-motor | Én motor, TipTap gjennom Edra, med to visninger. Kortene i Bildemodus prøves en halv dag før Bildemodus bygges. Editor.js er reserven for Bildemodus hvis prøven ikke holder. Endret 19.12.2026: én visning (se «Avgjort under bygging»). |
| Angre | Skal virke allerede i første utgave. |
| Omfang | Bare innlegg. WordPress har ingen blogg i dag, så alt lages i blogeditor, og det finnes ingen ukjente blokker. Sidene på `kode15.no` røres ikke. |
| Brukere | Alle som er logget inn i Kontakter som super admin. Kan endres senere. |
| Tilgang | Kun Tailscale først, med innlogging via Kontakter. Åpent nett senere, etter peker til `sikkerhetssjef`. |
| Publisering | Agentene lagrer bare utkast. Et menneske publiserer, med en knapp. |
| Stil | Standarden hentes fra WordPress-temaet på `kode15.no`. Innstillingene i blogeditor kan overstyre standarden, og overstyringen kan være ulik fra ett innlegg til det neste. |
| Feltene rundt innlegget | Fremhevet bilde, kategori og utdrag (ingress). Resten etter beste praksis i WordPress. Forfatteren er den som er logget inn. |
| Lister | Venter. `core/list` er ikke med i første utgave. |
| Flaten | KODE15s web-profil (norm «web-profil»), med inspirasjon fra `kode15.no`. |
| Retningen | Først og fremst et responsivt verktøy som er lett å lære. Det som brukes mye, ligger framme. Det som brukes sjelden, ligger i menyer. |
| Bygging | Chat 0 bygget alt autonomt og tok avgjørelsene underveis («Avgjort under bygging» under). |

Tre ting i konseptet er endret av dette: Editor.js er ikke lenger motoren
for Bildemodus, «lagring til JSON/DB» er lagring uten database, og Settings
UI styrer ikke temaet på `kode15.no`.

## Slik henger det sammen

Slik er det bygget. Avvikene fra forslaget i chat 0 står under «Avgjort
under bygging».

- **Flaten** (`flate/`, Svelte 5 og TypeScript) har samtalen til venstre
  og editoren til høyre. Den følger KODE15s web-profil: bare `--k15-*`,
  Montserrat i overskrifter og knapper, pilleknapper, kort med 14 px
  radius og logoen til kode15.app. Samtalen tegnes av Zoo Code, med de
  samme fargene (`docs/erfaringsoverforing.md`, E19). Tailwind brukes
  ikke.
- **Innlegget lever i nettleseren** mens det redigeres, som ett dokument
  i TipTap (`flate/src/innlegg/skjema.ts`: tittel og så blokker).
  Tekst og bilder er i det samme dokumentet, med én angrehistorikk.
- **Blokktreet** i WordPress-format (`core/paragraph`, `core/heading`,
  `core/image`, `core/gallery`, `core/quote`) er formatet for lagring og
  for agentene (`tre.ts`). `adapter.ts` går mellom dokumentet og treet,
  og `markup.ts` leser og skriver WordPress-markup.
- **Arbeidskopien.** Hver endring skrives etter 1,2 sekunder til
  `data/innlegg/` hos tjeneren. Innlegget overlever at vinduet lukkes,
  og en ny nettleser åpner det som ikke var lagret.
- **Agentene når innlegget gjennom vinduet.** Tjeneren er MCP-tjeneren
  `blogeditor` (`tjener/src/mcp.rs`). Et verktøykall legges i en kø
  (`bro.rs`), vinduet henter det, gjør endringen i editoren
  (`verktoy.ts`) og svarer. Er flere vinduer åpne, går kallet til det
  som sist ble brukt.
- **Lagring** går fra nettleseren til tjeneren (`/api/wp/…`), som kaller
  REST-API-et til WordPress med e-posten til den som er logget inn
  (`tjener/src/wp.rs`). Bare stiene editoren trenger, slipper gjennom.
  Nettleseren snakker aldri med WordPress selv.
- **Veien til WordPress** er Øst-Vest gjennom rutr-gateway
  (`http://wordpress-kode15-no.rutr.kode15.app`), uten hemmelighet.
  Rutr kjenner Blogeditor på nettet kallet kommer fra, og setter
  `X-Rutr-Drengr: blogeditor`. WordPress godtar kallet når det kommer
  fra rutr med den overskriften (`wordpress/blogeditor-bro.php`).
- **Containeren** har ikke `docker.sock`, ikke `~/dev` og ingen nøkkel
  til GitHub. Den står bare på nettet `rutr-blogeditor`. Montert er
  `data/` og `secrets/opper`, den siste skrivebeskyttet.

## Slik brukes editoren

- **Skriv.** Tittelen øverst, så teksten. `/` på en tom linje gir
  menyen: overskrift, underoverskrift, sitat, bilde, galleri. Marker
  tekst for boblen: fet, kursiv, lenke, overskrift, sitat.
- **Bilder.** Slipp et bilde i teksten, lim det inn, eller velg «Bilde»
  i `/`-menyen. Bildet vises med en gang og lastes opp til WordPress i
  bakgrunnen. «Fra biblioteket» i samme meny setter inn et bilde som
  ligger i WordPress fra før.
- **Ny blokk eller flytt en blokk.** Til venstre for blokken musen står
  over, står «+» og et grep. «+» gir en ny blokk under, med menyen:
  tekst, overskrift, bilde, galleri eller sitat. Dra i grepet for å
  flytte blokken. Enter på slutten av et avsnitt gir også et nytt. Alt + pil opp eller ned flytter blokken markøren står i.
- **Et valgt bilde** har en linje over seg: plassering (venstre, midt,
  høyre, bred), «Rediger bildet», bytt og slett. «Rediger bildet»
  roterer, speilvender og beskjærer, og endrer lys, kontrast og metning,
  med filtrene svart-hvitt, varm, kald og falmet. Det blir et nytt bilde
  i mediebiblioteket, og originalen står urørt. Dobbeltklikk på en
  skyver setter den tilbake.
- **Panelet «Blokk»** (blyanten i stripen) har det som brukes sjeldnere:
  alt-tekst, bredde, format, «Rediger bildet», og kolonner for galleri.
- **Feltene rundt innlegget** ligger i panelet «Bilde, utdrag og spor»
  (`Innleggspanel.svelte`), ikke på arket, så arket er innlegget slik
  det blir på nettstedet (testrapport 21.12). Panelet åpnes med statusen
  i stripen, med «Bilde, utdrag og spor» i `···`, og med «Legg til» i
  dialogen «Publiser» når utdraget eller bildet mangler. Det har sporet
  (med «Flytt til …»), fremhevet bilde (med «Rediger bildet» og
  «Fjern»), utdrag, og andre kategorier med «+ Ny».
- **Angre** er Ctrl+Z og Ctrl+Y, eller pilene i stripen. Det en agent
  gjør, er ett steg.
- **Lagre** er «Lagre utkast» (Ctrl+S). «Publiser» spør først. Et
  publisert innlegg får «Oppdater».
- **Statusen** i stripen sier også sporet: «Publisert i Kommende
  arrangementer · lagret». Uten spor står den gul.
- **«Innlegg»** i stripen åpner lista, med fanene «Kommende
  arrangementer» og «På huset» (samme form som fanene på `kode15.no`).
  Fanen «Alle» er tatt bort (testrapport 21.12). Lista åpner på sporet
  til innlegget som er åpent. Fanen har knappen for nytt innlegg i sitt
  spor. Det som ikke er lagret i WordPress ennå, står i fanen til
  sporet sitt, med merket «Bare her». Et gammelt innlegg uten spor står
  i begge fanene, med merket «Uten spor».
- **Et klikk på et innlegg** i lista viser valgene under raden. Under
  «Rediger» står «Åpne», «Flytt til» det andre sporet, og «Avpubliser»
  når innlegget er publisert. Under «Kopier» står et nytt innlegg fra
  dette i hvert av sporene. «Når sporet byttes» velger om Redaktøren
  skal skrive teksten om fra fremtid til fortid, eller omvendt. Det
  gjelder flytting, og kopi til det andre sporet. Et dobbeltklikk åpner
  innlegget med en gang. «Avpubliser» spør i raden, og endrer bare
  statusen i WordPress. Arbeidskopien får den nye statusen, så neste
  lagring ikke publiserer innlegget igjen (`lager.statusEndret`).
  Flytting og kopi lagres ikke: den som skriver, ser over og lagrer.
- **Flytte fra panelet:** «Flytt til …» i panelet spør først i
  `Sporbytte.svelte`, med det samme valget for Redaktøren. Lista og
  dialogen bruker den samme koden (`tilSpor` i `spor.ts`). Omskrivingen
  er en ny samtale hos Redaktøren (`POST /api/oppdrag` med `modus`), som
  ikke lagrer.
- **Endret i WordPress:** før Blogeditor lagrer et innlegg som finnes i
  WordPress, sjekker den om det er endret der siden det ble åpnet
  (`endretWp`). Er det det, lagres ingenting, og dialogen sier hvem som
  endret det og når (revisjonen, og navnet fra `users/{id}?_fields=name`,
  det eneste Blogeditor får lese om en bruker). Valgene er «Hent
  versjonen fra WordPress» og «Lagre over». Prøvd i prøveoppsettet med
  en egen bruker «Janne Prøve»: begge valgene virket, også etter en
  omstart med en gammel arbeidskopi. Prøvedataene er slettet.
- **Nytt innlegg fra dette** (menyen `···`): et nytt innlegg med
  tittelen, teksten, bildene, utdraget og stilen, i det sporet du
  velger. Det gamle røres ikke. Velges det andre sporet, får du det
  samme spørsmålet om omskriving.
- **Menyen `···`:** nytt arrangement, nytt innlegg i På huset, stil for
  innlegget, gjør om til utkast, forkast endringene, slett innlegget, og
  agentene og modellene.
- **Slett** (Jørn 24.12.2026): et innlegg, utkast eller publisert,
  slettes med «Slett» i valgene under raden i lista «Innlegg», i menyen
  `···` eller i stripen over et forslag. Det legges i papirkurven i
  WordPress. Meldingen har «Angre» i 30 sekunder, og gir innlegget
  tilbake med statusen det hadde. «Papirkurv» øverst i lista viser alt
  som er slettet, og «Hent tilbake» gjør det til et utkast. WordPress
  tømmer papirkurven etter 30 dager. Sletting for godt finnes ikke
  (`force` er stengt i `wp.rs`). Et innlegg som bare finnes her («Bare
  her»), slettes fra raden sin og kan ikke hentes tilbake. Agentene har
  ikke noe verktøy for sletting.
- **Forslag fra en agent** (Jørn 24.12.2026): et nytt innlegg en agent
  har lagret som utkast, et utkast Autoblog har laget av et brev, og en
  ny versjon en agent har laget (`ny_versjon`), har en stripe over
  innlegget. Der står hva det er, sporet som to valg, og «Slett»,
  «Behold som utkast» og «Publiser …». Valgene er stengt mens agenten
  arbeider. Merket ligger i arbeidskopien (`forslag`), ikke i
  WordPress, og går bort når innlegget publiseres, beholdes eller
  slettes.
- **Sporet der det publiseres:** spørsmålet «Publiser innlegget?» viser
  sporet som to valg. Byttes det der, skrives ikke teksten om.
  Sletting, forslag og sporvalget er satt i drift 24.12.2026 kl. 14.08
  (861c043, `healthz` ok). Prøvd i sandkassen i et vindu: slett utkast
  og publisert fra lista, «Angre», «Hent tilbake» fra papirkurven,
  slett fra menyen og fra stripen, og Autoblog startet på et brev med
  stripen stengt mens den arbeidet og åpen etterpå. Ikke prøvd i den
  ekte Blogeditor, som krever innlogging i Kontakter. Et utkast som
  aldri har vært publisert, får adressen `__trashed` av WordPress i
  papirkurven og beholder den etter gjenoppretting: `hentTilbake`
  tømmer den, så WordPress lager adressen av tittelen ved publisering.

## Avgjort under bygging

Jørn ga chat 0 fullmakt til å avgjøre underveis. Dette er avgjørelsene,
så de kan gjøres om:

| Emne | Avgjørelse | Hvorfor |
|---|---|---|
| Edra | Ikke brukt. Editoren er TipTap 3 direkte, med egne menyer i Svelte. | Edra er en ferdig editor med eget utseende og eget skjema. To visninger av ett dokument og WordPress-blokkene krevde eget skjema uansett, og egne menyer følger web-profilen. |
| Kortene i Bildemodus | Samme editor med en annen CSS. Editor.js ble ikke nødvendig. | Prøven holdt: dra et kort, beskjær, og bilde til venstre med tekst rundt. |
| Én visning (Jørn 19.12.2026) | Tekstmodus og Bildemodus er slått sammen. Grepet ved blokken musen er over, gjør det kortene gjorde. | Én ting mindre å lære. Bildemodus var bare et annet utseende på det samme dokumentet. |
| Bilderedigering (Jørn 19.12.2026) | Eget bildeverktøy (`Bilderedigering.svelte`), ikke Editor.js. Rotering, speilvending og beskjæring gjøres av WordPress i ett kall (`POST /media/{id}/edit`, `modifiers`). | Editor.js er en blokkeditor og kan ikke redigere bilder. Lagt inn i dokumentet ville den gitt to angrehistorikker. WordPress 7.2 kan rotere, speilvende og beskjære selv, uten nye biblioteker. |
| Bilder før opplasting (Jørn 21.12.2026) | Nettleseren snur bildet etter kameraet, skalerer det til høyst 2560 piksler og koder det på nytt uten EXIF (`forbered.ts`), før det går til WordPress. Størrelsene til leserne lager WordPress (11 størrelser og `srcset`), som WebP fra 23.12 (se under). sharp ble vurdert og valgt bort. | sharp kom ferdig bygget på glibc, men ville vært en Node-tjener ved siden av Rust (norm «stack»). Målt: 3 s og 370 MB for ett mobilbilde i tre bredder som WebP og AVIF, og 1,25 GB for åtte samtidig. Bredder fra Blogeditor ville blitt egne bilder i WordPress med 11 størrelser hver, og `<picture>` i innlegget er ikke markupen WordPress skriver. Prøvd i prøveoppsettet: et mobilbilde på 6,6 MB med GPS ble 1,1 MB, 1920×2560 og stående, uten GPS, retning eller kameranavn. AVIF og WebP til leserne er en innstilling i Imagify, som står av. |
| Lys, kontrast og filtre (Jørn 19.12.2026) | I det samme verktøyet, uten Filerobot. Nettleseren regner ut bildet med det samme CSS-filteret som visningen bruker (`bildefilter.ts`), og laster det opp som et nytt bilde. Pikslene hentes gjennom tjeneren (`GET /api/wp-bilde/{id}`), fordi WordPress ikke gir filene med CORS. | Filerobot er 1,45 MB (435 kB komprimert), med React, Konva og et eget utseende, og den nyeste versjonen er en beta. Low latency går foran. |
| Broen til vinduet | Lang spørring (`/api/bro/neste`), ikke WebSocket. | Enklere gjennom Tailscale Serve og senere rutr, og like rask: kallet ligger og venter på tjeneren. |
| Blogeditor mot WordPress | Ingen delt hemmelighet (Jørn 19.12.2026). Mu-pluginen `wordpress/blogeditor-bro.php` godtar kallet når det kommer fra rutr-gateway (`BLOGEDITOR_KILDER`) med `X-Rutr-Drengr: blogeditor`, og bruker e-posten til den innloggede. | Norm «kontoer»: ingen hemmeligheter Øst-Vest. Identiteten gir ingen rettigheter alene: kallet gjelder som WordPress-brukeren med samme e-post. Den første løsningen (15.12) var en delt hemmelighet, `shared/blogeditor-wordpress`. Den er avlyst. |
| Adressen kallet kommer fra | Broen leser adressen på forbindelsen fra Apache (`BLOGEDITOR_AVSENDER`, satt av `wordpress/blogeditor-bro.conf`), ikke `REMOTE_ADDR`. | WordPress-imaget har `mod_remoteip` slått på. Da er `REMOTE_ADDR` det som står i `X-Forwarded-For`, og det kan den som kaller, skrive selv. Målt 19.12: med `REMOTE_ADDR` slapp et kall rett fra verten inn som Jørn, og det ekte kallet gjennom rutr ble avvist. |
| Forfatteren | WordPress-brukeren med samme e-post som den som er logget inn. Finnes ingen, svarer WordPress 403, og flaten sier det. | Ingen kobling å vedlikeholde utenom e-posten. |
| Prøver mot WordPress | Et eget prøveoppsett (`test/wordpress/start.sh`): prøve-WordPress i samme versjon som `kode15.no` (7.2), en liksom-rutr foran den, og en egen prøve-Blogeditor på port 8512 med egne data. | `kode15.no` er i drift, og den ekte Blogeditor er koblet dit. Prøveoppsettet har ingen vei til `kode15.no`, så en prøve kan ikke skrive dit. |
| Beskjæring | Et nytt bilde i WordPress (`POST /media/{id}/edit`). Originalen står urørt. Gjelder også rotering og speilvending. | Utsnittet følger da med til siden uten egen CSS, og kan gjøres om. |
| Stil per innlegg | Skrives som WordPress' egne stilattributter på hvert avsnitt og hver overskrift. Fem valg: størrelse, linjehøyde, tekstfarge, farge og vekt på overskriftene. | Ingenting skyves inn i temaet, og innlegget ser likt ut uten Blogeditor. |
| Σ | Tatt ut. | Blogeditor har ikke noe repo for innhold. |
| Agentene (Jørn 23.12.2026) | Redaktør (kontroll: GPT), Tekst (sterk: Claude Opus), Bilde (middels: ser bilder) og Autoblog (sterk, het Dirigent til 24.12). Hver har en knapp over skrivefeltet, og en samtale starter hos den som trykkes. | Redaktør og Tekst har hver sin produsent: den som retter, skal ikke være den som skrev. Språkvask og kontroll er Redaktørens. Erstatter Redaktør, Skribent, Språkvask og Kontrollør. |
| Sporene under «Aktuelt» (Jørn 19.12.2026) | To kategorier i WordPress, kjent igjen på adressen: `kommende-arrangementer` og `pa-huset` (`flate/src/innlegg/spor.ts`). Blogeditor lager dem første gang de trengs. | Siden «Aktuelt» på `kode15.no` lages i `wordpress-kode15-no` og henter innleggene på de samme kategoriene. Ingen ny datamodell. |
| Stikkord, adresse og publiseringstid | Ikke i flaten. Adressen lager WordPress av tittelen. | Jørn nevnte fremhevet bilde, kategori og utdrag som de viktige. |

## Etappene

### Etappe 0: kopien av Ravnkodr

- [x] Eksakt kopi av `ravnkodr` ved `251e1b9` i én commit, uten endringer
      (`4e40953`).
- [x] Ut av kopien: `docker.sock`, `~/dev`, GitHub-appen og nøkkelen,
      velgeren av Prosjekter, `bygg` og `sjekk`, malen for nye Prosjekter,
      sperren i terminalen, nettleseren til agentene og Σ (`33f6b9f`).
- [x] Navnet er `blogeditor` i kode, image, container og innstillinger.
- [x] Alle agentene har bare gruppen `mcp`, og de innebygde modusene i
      Zoo Code er overstyrt med tomme. Arbeidsmappen til Zoo Code er tom.
      Sett i `custom_modes.yaml` slik Zoo Code har den.
- [x] `shared/opper` er levert av Bitvordr til `secrets/opper/`
      (Jørn 19.12.2026). `GET /api/modeller` svarer med modellene fra Opper.
- [x] Oppe på port 8510 bak Tailscale Serve (`:8447`), bare for Jørns
      Tailscale-bruker.
- [x] En samtale mot Opper virker. Prøvd av Jørn 19.12.2026 i flaten.
- [x] `docs/erfaringsoverforing.md` er ført videre for Blogeditor.
- [x] `README.md` med «Lenker» og `AGENTS.md`.

Ferdig når: en agent som blir bedt om å lese en fil eller kjøre en
kommando, ikke har verktøyet til det, og `docker inspect` viser at
containeren verken har `docker.sock` eller `~/dev`.
**Status:** `docker inspect` er sett. Nøkkelen er på plass, men prøven
der en agent blir bedt om å lese en fil eller kjøre en kommando, er ikke
gjort.

### Etappe 1: blokktreet og WordPress-markup

- [x] Typene for treet (`tre.ts`): `id`, `name` og `attributes` for de
      fem blokkene, med `align`, `sizeSlug` og media-`id` som i WordPress.
- [x] Leseren (`markup.ts`): `@wordpress/block-serialization-default-parser`
      gir rammene, og resten hentes ut av HTML-en per blokk.
- [x] Serialisereren skriver markup som WordPress 7.2 godtar uten
      rettelser. Fasiten (`fasit-wp72.json`) er skrevet av WordPress selv,
      med `wp.blocks.serialize` i blokkeditoren.
- [x] Et innlegg med en blokk treet ikke kjenner, åpnes ikke for
      redigering. Flaten sier hvilke blokker det gjelder.

Ferdig når: en samling innlegg går fra markup til tre og tilbake uten
endring, og WordPress' egen validering godtar hver blokk.
**Status:** levert. 87 prøver i `flate` (`npm test`). Valideringen er
gjort i blokkeditoren i prøve-WordPress (`wp.blocks.parse`, alle
`isValid`), ikke med pakken `@wordpress/blocks` i testene.

### Etappe 2: Tekstmodus

- [x] Sammenhengende skriving med boblemeny ved markering og
      `/`-kommandoer. Bilder vises i teksten med en liten verktøylinje.
- [x] Adapteren mellom dokumentet og treet er tapsfri for de fem blokkene
      og for fet, kursiv og lenker.
- [x] Angre og gjør om (Ctrl+Z og Ctrl+Y).

Ferdig når: et innlegg skrevet i Tekstmodus gir samme tre etter lagring
og ny åpning, og hver endring kan angres. **Status:** levert, prøvd i et
hodeløst vindu.

### Etappe 3: Bildemodus

- [x] Prøven først: dra et kort, beskjær et bilde, og bilde til venstre
      med tekst rundt. Den holdt, så Editor.js er ikke brukt.
- [x] Adskilte kort med dra-og-slipp.
- [x] Bildestørrelse, beskjæring, justering mot tekst og bildetekst.
- [x] Galleri, med kolonner, beskjæring til like ruter og bildetekster.
- [x] Bytte mellom modusene uten sidelasting. Markøren står der den sto.
- [x] Én angrehistorikk for begge modusene.

Ferdig når: en endring gjort i Bildemodus kan angres i Tekstmodus, og
omvendt. **Status:** levert, prøvd i et hodeløst vindu. Erstattet
19.12.2026 av én visning (Jørn): grepene og bildeverktøyet er der, og
modusene er tatt bort.

### Etappe 4: WordPress

- [x] Øst-Vest-ruten til `wordpress-kode15-no` virker (19.12.2026):
      `GET /rutr-hvem` svarer `blogeditor`, og `users/me` gjennom
      Blogeditor svarer med Jørns bruker på `kode15.no` (administrator).
- [x] Liste over innleggene, åpne, og lagre som utkast.
- [x] Bilder lastes opp til `/wp-json/wp/v2/media`. `id` og adressene
      settes i bildeblokken.
- [x] Knappen «Publiser», bare for mennesker, med bekreftelse.
- [x] Innlegget er gyldig i blokkeditoren i wp-admin.
- [x] Fremhevet bilde, kategori (også ny) og utdrag.

Ferdig når: et innlegg med alle de fem blokkene er skrevet i
blogeditor, lagret som utkast, publisert av Jørn og lest på `kode15.no`.
**Status:** alt er gjort mot prøve-WordPress, der «Prøveinnlegg fra
Blogeditor» ligger publisert. Blogeditor er koblet til `kode15.no`, og
lesing og skriving er prøvd 19.12 (utkast, endring, bilde, papirkurv;
prøvene er slettet for godt). Det første innlegget som blir stående,
skriver og publiserer Jørn.

### Etappe 5: agentene

- [x] MCP-tjeneren `blogeditor` med `les_innlegg`, `skriv_innlegg`,
      `sett_inn`, `endre_blokk`, `flytt_blokk`, `slett_blokk`,
      `sett_felter`, `lagre_utkast`, `se_bilde`, `rediger_bilde`,
      `ny_versjon` og `les_vedlegg`. Det finnes ikke noe verktøy for å
      publisere.
- [x] En endring fra en agent er ett steg i angrehistorikken. Prøvd:
      fire kall, fire Ctrl+Z, fire Ctrl+Y.
- [x] Roller for innhold: Redaktør, Tekst, Bilde og Autoblog (23.12.2026,
      erstatter Redaktør, Skribent, Språkvask og Kontrollør), med
      instruksene fra Jørn i `hugr/regler/<modus>/`.
- [x] Agentknappene over skrivefeltet, i stedet for «Start New Task»
      (`docs/erfaringsoverforing.md`, E21). Uten en samtale i gang
      sendes ingenting før en agent er trykket. Står markøren i tekst
      eller et bilde, er Tekst eller Bilde uthevet og arbeider med den
      blokken.
- [x] Autoblog på e-post, etappe A (24.12.2026): et brev til
      `autoblog@kode15.no` venter i stripen over samtalen, og et
      menneske starter Autoblog med ett klikk. Bildene i brevet settes
      inn av flaten, fordi agentene ikke kan sette inn bilder. Prøvd i
      sandkassen med en stedfortreder for epost.
- [ ] Autoblog på e-post, etappe B og C: Autoblog starter selv for
      avsendere Jørn har godkjent, og arbeider uten at et vindu er
      åpent. Krever at innlegget og verktøyene kan leve hos tjeneren,
      ikke bare i vinduet. Ikke bygget.
- [ ] Bilde lager bilder: generering finnes ikke. Bilde kan se, velge
      og redigere det som finnes.
- [x] Skrivestilen er gitt som regel (`hugr/regler/felles/10-skrivestil.md`).
- [x] «Last opp fil» er beholdt. Agentene leser fila med `les_vedlegg`.

Ferdig når: «skriv et innlegg av dette dokumentet» gir et utkast i
editoren som brukeren kan angre, og tiden og kostnaden er målt.
**Status:** verktøyene er prøvd ved å kalle MCP-tjeneren direkte. Jørn
har prøvd én samtale (19.12): agenten brukte `les_innlegg` og svarte.
Hele runden med «skriv et innlegg av dette dokumentet», og målingen av
tid og kostnad, står igjen. Bilder kan agentene
ikke sette inn eller flytte inn fra et vedlegg: de kan endre alt-tekst
og bildetekst, og flytte og slette bildeblokker.

### Etappe 6: stil og innstillinger

- [x] Editoren viser innlegget med stilen fra temaet på `kode15.no`
      (Sydney, verdiene lest av siden 15.12.2026). All stil går gjennom
      `--editor-*` på roten (`innhold.css`).
- [x] «Stil for innlegget» endrer variablene mens man ser på.
- [x] En overstyring gjelder ett innlegg og skrives i markupen med
      WordPress' egne stilattributter.

Ferdig når: to innlegg med ulik overstyring ser ut på `kode15.no` som de
gjør i editoren, og et innlegg uten overstyring ser ut som temaet.
**Status:** attributtene står i den publiserte siden i prøve-WordPress.
**Ikke sammenlignet med `kode15.no`:** prøve-WordPress har et annet tema.
Se «Åpent» om flytende skriftstørrelse.

### Etappe 7: innlogging og navn

- [x] Rettigheten `blogeditor:redigere` og den offentlige klienten
      `blogeditor` er registrert i Kontakter
      (`kontakter/docs/koble-til-kontakter.md`). Klienten har begge
      adressene: `/oidc/tilbake` og `/` (for utloggingen). Rettigheten
      laget Jørn i flaten (22.12). Én rettighet per Drengr, og
      rettigheter og roller lages bare av Jørn.
- [x] Rollen «Blogeditor» i Kontakter har `blogeditor:redigere`, den
      ene rettigheten (Jørn 22.12.2026). Den gir alt, også å publisere. Jørn
      bestemte 19.12.2026: rollen kan gis til super admin og til hvilken
      som helst annen kontakt. Det erstatter beslutningen fra 15.12 om at
      bare super admin slipper inn, og ønsket om at rollen «Super admin»
      skal kunne få nye rettigheter. Ingen endring i Kontakter trengs.
      Rollen har Jørn. Janne skal ikke ha den (Jørn 22.12).
- [x] Innlogging med OIDC (`tjener/src/innlogging.rs`): offentlig
      klient med PKCE (S256), scope `openid profile email`. Nettleseren
      går til `https://kontakter.kode15.app`, og tjeneren henter token,
      userinfo og nøklene over Øst-Vest (`http://kontakter.rutr.kode15.app`).
      Signaturen på ID-tokenet (ES256) sjekkes, fordi Øst-Vest ikke er
      TLS. Hver sti unntatt `/oidc/*`, `/flate/*` og `/healthz` krever en
      økt før code-server ser den. En side sendes til innloggingen, og
      `fetch` og WebSocket får 401, og flaten laster siden på nytt.
- [x] Stille innlogging: `prompt=none` først, og vanlig innlogging når
      Kontakter svarer `login_required`. Økten varer like lenge som
      tilgangstokenet (1 time), og fornyes i en skjult ramme før den går
      ut. Rettigheten spørres på nytt hos Kontakter etter
      `kode15_sjekk_sekunder` (300), og `gyldig_til` håndheves.
- [x] Én skriver om gangen. Den neste ser «Jørn skriver i Blogeditor nå»
      og kan ta over.
- [x] Hver person er sin egen bruker i WordPress, funnet på e-posten
      fra Kontakter og med navnet derfra (Jørn 21.12). Broen 0.4.0 lager
      brukeren første gang, og skriver `sub` på innlegget
      (`_blogeditor_person`).
- [x] `https://blogeditor.kode15.app` i modus web bak rutr-gateway
      (Jørn 21.12: åpent nett, ikke «Kun Tailscale»). Tailscale Serve på
      `:8447` er stengt (22.12).
- [x] Terminalen i code-server er lukket for mennesker også, og
      nøkkelen til Opper er utenfor rekkevidde (se «Prøvd, og hvordan»).
- [x] Logoen i flaten går til `https://kode15.app/`, og `blogeditor`
      står i Drengr-menyen der (KODE15AS, Jørn 22.12).

Ferdig når: en person med rollen «Blogeditor» kommer inn med
innloggingen fra Kontakter, og en innlogget person uten rollen gjør det
ikke.
**Status:** levert og prøvd i drift 21.–22.12.2026:

| Prøve | Resultat |
|---|---|
| Ekte innlogging (Jørn, passkey): kodebyttet over rutr, signaturen, `name` og rettigheten fra userinfo | Virker, tre ganger 22.12 |
| «Logg ut» via `oidc/logout`, tilbake til `https://blogeditor.kode15.app/` | Virker, to ganger |
| Omstart: rett inn igjen med `prompt=none` | Virker: omstart 12:38:04, innlogget 12:38:06 uten at Jørn gjorde noe |
| Uten økt: en side går til Kontakter, `/api` og `/ide/` (ramme og WebSocket) får 401, `/mcp` 403 | Virker |
| Kall fra rutr med en falsk overskrift fra Tailscale | Slipper ikke inn |
| Publisering i sandkassen | Virker (gjennom Tailscale-veien) |
| En innlogget person uten rollen | Ikke prøvd med en ekte person. Svaret er en kort side med «Logg ut» |
| «Logg ut overalt» i Kontakter, og inn igjen | Virker (Jørn 22.12) |

Første innlogging viste at e-posten til Jørn i Kontakter er
`jorn@kode15.no`, ikke den på `kode15.no`. Broen lagde da to nye brukere
samtidig (id 3 og 4). Det er rettet med en lås i broen. Etter ja fra
Jørn har brukeren `jorn` (id 2) fått `jorn@kode15.no`, og id 3 og 4 er
slettet (de hadde ikke skrevet noe). Backup:
`~/backups/wordpress-kode15-no-2026-12-22-brukere/`.

## Det som gjenstår

I den rekkefølgen det låser opp mest:

1. ~~Nøkkelen til Opper.~~ Levert 19.12.2026, og Jørn har prøvd en
   samtale med en agent, som virket. Det som står igjen, er prøvene i
   etappe 0 og 5 med en modell: en agent som blir bedt om å lese en fil,
   kan ikke, og «skriv et innlegg av dette dokumentet» gir et utkast som
   kan angres. Mål tid og kostnad.
2. ~~Koblingen til `kode15.no`.~~ Gjort 19.12.2026, uten hemmelighet.
3. **Første innlegg på `kode15.no`**, publisert av Jørn, og
   sammenligningen av stilen mot editoren (etappe 4 og 6). Veien er
   prøvd 19.12 med et utkast og et bilde som er slettet igjen.
4. ~~Innlogging gjennom Kontakter~~ (etappe 7). Gjort 21.–22.12.2026.
5. ~~Terminalen i code-server~~ er lukket (22.12.2026).
6. ~~Et ekte brev hele veien.~~ Gjort 24.12 kl. 13.39: Jørn startet
   Autoblog på brevet «autoblog» i den ekte Blogeditor. Utkastet ble
   lagret (innlegg 374) etter 3 minutter for $0,53, med 24 kall til
   modellene og ingen løkker. Brevet står i Levert. Ikke sett:
   vekkingen av et brev som kommer mens lytteren står.
7. ~~Autoblog med ekte bilder.~~ Sett i samme kjøring: fotografiet ble
   stående, med alt-tekst og bildetekst fra Bilde.
8. **Fremhevet bilde fra agentene.** Brevet ba om forsidebilde, men
   agentene har ikke noe verktøy som setter det (`sett_felter` tar
   tittel, utdrag og kategori). Autoblog meldte det som en mangel.
9. **Raskere og dyktigere Autoblog.** Funnene fra kjøringen 24.12:
   Redaktøren brukte 73 av 181 sekunder og nesten halve kostnaden,
   hver agent leser innlegget og ser på bildet på nytt, og Autoblog
   kalte vedlegget `KODE15-moteomrade.png` selv om fila het
   `image001.png`. Ikke bestemt hva som gjøres.

## Hos andre drenger

Ingen drengr endrer en annens fasit. Behovene er meldt som pekere i
eier-repoet. Blogeditor har ikke endret noe hos de andre utenom pekerne.

| Drengr | Hva blogeditor trenger | Peker |
|---|---|---|
| `bitvordr` | `shared/opper` er levert til `secrets/opper/` (19.12). `shared/blogeditor-wordpress` er avlyst (Jørn 19.12) | `bitvordr/handover/2026-12-15-peker-fra-blogeditor-opper-og-wordpress.md` |
| `bitvordr` (sletting) | Gjort der 24.12, herfra med Jørns fullmakt (commit 4f75671): «Slett» på raden med dialog, valg om Bitwarden og én times angrefrist. I drift kl. 13.23. Ikke prøvd mot Bitwarden: det gjør Jørn når han sletter `epost/epost-leveranse/USER` | `bitvordr/handover/2026-12-24-peker-fra-blogeditor-sletting.md` |
| `wordpress-kode15-no` | Gjort der 19.12: eget nett, en bruker med Jørns e-post, og broen 0.3.0 med `blogeditor-bro.conf` og `BLOGEDITOR_KILDER`. Grensene for opplasting var 512M hele tiden. Ingenting gjenstår | `wordpress-kode15-no/handover/2026-12-19-peker-fra-blogeditor-bro-0-3-0.md` |
| `rutr-gateway` | Gjort der 19.12: oppføring i drengregisteret, nettet `rutr-blogeditor` og Øst-Vest-ruten for `/wp-json/*`. 21.12: Øst-Vest til Kontakter (`/oidc/token`, `/oidc/userinfo`, `/oidc/jwks`), og Nord-Sør `blogeditor.kode15.app` i modus web (lagt inn herfra, på Jørns fullmakt) | `rutr-gateway/handover/2026-12-19-peker-fra-blogeditor-staar-paa-nettet.md` |
| `wordpress-kode15-no` (Aktuelt) | Siden «Aktuelt» henter innleggene på kategoriene `kommende-arrangementer` og `pa-huset` | `wordpress-kode15-no/handover/2026-12-19-peker-fra-blogeditor-sporene-under-aktuelt.md` |
| `kontakter` | Klienten `blogeditor`, rettigheten `blogeditor:redigere` og rollen «Blogeditor» (21.–22.12). Kvittering med prøvene: `kontakter/handover/2026-12-21-kvittering-fra-blogeditor.md` | `handover/2026-12-21-peker-fra-kontakter-innlogging.md` |
| `wordpress-kode15-no` (broen) | Broen 0.4.0 med låsen (22.12): egen bruker per person, laget første gang, navnet fra Kontakter. Brukeren `jorn` har `jorn@kode15.no` | |
| `deploi-dns` | A-post `blogeditor.kode15.app` til `62.92.43.149` (21.12, commit 08b3f68, lagt inn herfra) | |
| `KODE15AS` | `blogeditor` i Drengr-menyen på `https://kode15.app` (22.12, på beskjed fra Jørn) | |
| `sikkerhetssjef` | Peker om at blogeditor er på åpent nett (22.12) | `sikkerhetssjef/handover/2026-12-22-peker-fra-blogeditor-paa-aapent-nett.md` |
| `epost` | Gjort der 24.12, herfra med Jørns fullmakt (commit 8822250): leveransen gir Blogeditor `autoblog@kode15.no` på `X-Rutr-Drengr` (`EPOST_EIER_AUTOBLOG`), `GET /melding/{uid}` gir brevteksten, og epost vekker Blogeditor (`EPOST_VEKK_AUTOBLOG`). Epost står på `rutr-epost`. Postboksen er ikke slått på: STW avviser innloggingen | `epost/handover/HANDOVER.md` |
| `rutr-gateway` (e-post) | Gjort der 24.12, herfra med Jørns fullmakt (commit f9a80f4): `blogeditor` i `brukes_av` for `epost:8105`, og Øst-Vest-ruten `blogeditor.rutr.kode15.app`, bare `POST /epost/ny-post` og bare for `epost` | `rutr-gateway/handover/HANDOVER.md` |

## Åpent

Avgjøres av Jørn:

- **Lister** (`core/list`) venter. Agentene får beskjed om å skrive
  punkter som avsnitt.
- **Stikkord, adresse og publiseringstid** er ikke i flaten.
- **Bilder fra agentene.** Skal en agent kunne sette inn et bilde fra
  mediebiblioteket eller fra et vedlegg?
- **Bildefilene på `kode15.no`** hentes av tjeneren på den offentlige
  adressen WordPress oppgir, ikke over Øst-Vest: rutr-gateway slipper
  bare `/wp-json/*` gjennom. Bare filer under `/wp-content/uploads/`
  hentes, og ingen hemmelighet følger med. Skal det gå over Øst-Vest,
  må rutr-gateway åpne `GET /wp-content/uploads/*` for Blogeditor.
- **Hvor innleggene vises på `kode15.no`.** Jørn lager «AKTUELT» i
  menyen i `wordpress-kode15-no` (19.12.2026), med «Kommende
  arrangementer» øverst og «På huset» under. `blog_public=0`. Det finnes
  ikke noe byrå: KODE15 gjør alt på `kode15.no` selv.
- **Datoen for et arrangement.** «Kommende» trenger datoen
  arrangementet er, ikke datoen innlegget ble publisert. Blogeditor har
  ikke noe slikt felt. Avgjøres sammen med siden i `wordpress-kode15-no`.
- **Norm «verktøy»** nevner ikke unntaket for blogeditor. Jørn avgjør
  om normen skal endres i `raven-platform`.
- **Prøveoppsettet** står oppe på raven: prøve-WordPress (`:8448` på
  tailnettet), liksom-rutren og prøve-Blogeditor (`127.0.0.1:8512`).
  Det er der prøvene går nå som den ekte er koblet til `kode15.no`.
  `test/wordpress/start.sh fjern` tar det bort.
- **Sandkassen** (Jørn 21.12.2026): prøve-Blogeditor er også på
  tailnettet, `:8449`, så mennesker kan prøve alt, også «Publiser»,
  uten at noe havner på `kode15.no`. Stripen sier «Sandkasse»
  (`BLOGEDITOR_SANDKASSE=ja`). Prøve-WordPress er en tom WordPress med
  standardtemaet, ikke en kopi av `kode15.no`.

Kjent, ikke løst:

- **Agenten kjenner ikke editoren.** Jørn spurte hvordan bildet
  redigeres. Agenten svarte at det må gjøres i et eget bildeprogram,
  men editoren har «Rediger bildet» over et valgt bilde. Reglene
  (`hugr/regler/felles/`) sier hva agenten kan, ikke hva editoren kan.
  En kort bruksanvisning som regel løser det.
- **Imagify er tatt bort** (Jørn 23.12.2026). Kvoten var brukt opp, så
  ingenting ble optimalisert, og WebP-filene den laget, ble aldri vist
  til leserne. Nå lager WordPress selv størrelsene av JPEG og PNG som
  WebP (`wordpress/kode15-webp.php`, kvalitet 86). Prøvd i prøveoppsettet
  med et bilde på 3000×2000 lastet opp gjennom Blogeditor: `large` ble
  `…-1024x683.webp` på 104 kB, mot 148 kB som JPEG. WordPress lagrer også
  hele bildet som WebP (`source_url`), og JPEG-originalen står som
  `original_image`. `mime_type` sier fortsatt `image/jpeg`. «Rediger
  bildet» (roter og lysere) ga et nytt WebP-bilde med WebP-størrelser.
  Bildene fra før er som de var. Imagify er slått av, ikke slettet.
- **Terminalen i code-server** er lukket (22.12.2026), i tre lag:
  tjeneren starter som root, leser nøkkelen til Opper i `/hemmelig` (bare
  root kan åpne mappen) og går over til `coder` før noe annet. En prosess
  som `coder` kan ikke lese nøkkelen, minnet til tjeneren eller miljøet
  til PID 1 (prøvd). Prosessene i containeren når bare `/intern/` og
  `/mcp`, ikke `/api/wp`. Panelet med terminalen er skjult, tastene er
  tatt bort, og skallet er `/usr/sbin/nologin`. En ny nøkkel fra
  Bitvordr gjelder etter en omstart.
- **Flytende skriftstørrelse.** Prøve-WordPress gjør en overstyrt
  størrelse på 20 px om til `clamp(14px, …, 20px)` i den publiserte
  siden, fordi temaet der har flytende typografi. På en smal skjerm er
  teksten da mindre enn i editoren. Om temaet på `kode15.no` gjør det
  samme, er ikke sett.
- **Én bruker om gangen.** Innlegget lever i vinduet. To personer i
  samme innlegg samtidig overskriver hverandre: den som lagrer sist,
  vinner. Det samme gjelder et innlegg som endres i wp-admin mens det er
  åpent i Blogeditor.
- **Mobil.** Flaten er laget for en bred skjerm. Smal skjerm er ikke
  prøvd.
- **Fart.** Editoren svarer uten å vente på tjeneren: lagring og
  opplasting går i bakgrunnen. Farten på agentene er ikke målt. Én
  samtale (19.12) tok 17 sekunder med to kall. Modell og tenkenivå per rolle står i
  `hugr/agenter.json`, og kan endres under «Agentene og modellene».
- **Nettet.** Pekeren i `ravnkodr/handover/` fra 14.12.2026 sier at det
  ikke skal være eget nett per drengr. Norm «rutr» og `rutr-gateway` sier
  ett nett per drengr. Blogeditor følger normen.

## Prøvd, og hvordan

Alt under er gjort 15.12.2026 mot containeren som kjører, koblet til
prøve-WordPress, i et hodeløst Chromium-vindu (`test/vindu.mjs`).

- Skriving, `/`-menyen, boblen (fet, lenke), og angre og gjør om.
- Bilde lastet opp fra en fil, byttet, beskåret til 1:1 (nytt bilde i
  WordPress, 1000 × 1000), lagt til venstre med tekst rundt, og galleri.
- Kort dratt til ny plass i Bildemodus, og angret i Tekstmodus.
- Fremhevet bilde valgt fra mediebiblioteket, kategori og utdrag.
- Bilde satt inn i teksten fra mediebiblioteket, og angret.
- Fokus: editoren beholder det mens samtalen laster, og et klikk i
  samtalen flytter det dit.
- Lagret som utkast, publisert med bekreftelse, oppdatert, og flyttet
  til papirkurven.
- Stil for innlegget, og at attributtene står i den publiserte siden.
- Hvert verktøy for agentene, kalt rett mot `/mcp` fra containeren.
  `/mcp` og `/intern/` utenfra: 403.
- Flaten gjennom Tailscale-adressen: Montserrat lastet, samtalen oppe.
- `cargo test` (21), `npm test` (87) og `svelte-check` (0 feil).

Ikke prøvd: alt som trenger en modell, en vanlig nettleser med en
person ved tastaturet (fildialogen, dra med mus, lim inn bilde), store
bilder gjennom Tailscale Serve, smal skjerm, og skriving til `kode15.no`.

Gjort 19.12.2026, etter at hemmeligheten mot WordPress ble tatt bort:

- `test/wordpress/prov-bro.sh` (18 punkter, alle holdt): et kall gjennom
  liksom-rutren fra nettet til Blogeditor gjelder som brukeren, og
  `X-Rutr-Drengr` fra den som kaller, erstattes. Et kall fra et annet
  nett stoppes av rutr. Et kall rett til WordPress får 403, også med
  `X-Rutr-Drengr: blogeditor`, `X-Forwarded-For` satt til adressen til
  rutr, eller en overskrift med samme navn som variabelen fra Apache.
  Gjennom prøve-Blogeditor: utkast laget, bilde lastet opp, utkastet i
  papirkurven, og alt slettet etterpå.
- Motprøve: med `REMOTE_ADDR` i broen i stedet for adressen på
  forbindelsen feilet fem av punktene. Kallet rett fra verten med
  `X-Forwarded-For` slapp inn som Jørn, og det ekte kallet ble avvist.
- Den ekte Blogeditor på `rutr-blogeditor` (`172.31.200.211`):
  `/rutr-hvem` svarer `blogeditor`, `api.opper.ai` nås, og `users/me`,
  innleggslista og kategoriene på `kode15.no` leses som Jørns bruker
  (ID 2, administrator). Flaten åpnet i et hodeløst vindu mot begge.
  Bare lesing: ingenting er skrevet til `kode15.no`.
- `cargo test` (22), `npm test` (87) og `svelte-check` (0 feil).

Gjort 19.12.2026 av agenten i `rutr-gateway`, som Jørn ba gjøre ferdig
kjeden på tvers av drengene. Ingenting i koden her er endret.

- `kode15.no` kjører broen 0.3.0 (wordpress-kode15-no `3d530b5`), og
  `mod_remoteip` der stoler bare på rutr-gateway.
- Gjennom den ekte Blogeditor som Jørn (`127.0.0.1:8510`), mot
  `kode15.no`: `users/me` 200, nytt utkast 201, endring med fremhevet
  bilde 200, bilde på 263 kB lastet opp 201 og nådd på `kode15.no`,
  alt-tekst 200, papirkurv 200. `?force=true` ble stoppet av Blogeditor
  (403). Utkastet (351) og bildet (352) er slettet for godt i WordPress
  etterpå, med filene.
- En kropp på 64 MiB til `media` kom helt fram til WordPress (400 uten
  `Content-Disposition`, så ingenting ble lagret). 64 MiB + 1 byte gir
  413 fra rutr, og Blogeditor svarer «WordPress svarte ikke med JSON
  (status 413)». Flaten stopper slike filer før de sendes.
- Forfalskning mot `kode15.no`: port 8095 med `X-Rutr-Drengr`,
  `X-Blogeditor-Bruker` og `X-Forwarded-For` satt til adressen til rutr
  gir 403. Det samme fra internett gir 403.
- Ikke prøvd: publisering, og et bilde over 263 kB lagret i
  mediebiblioteket (hvert bilde går til Imagify).

Gjort 19.12.2026, kl. 16, etter samtalen Jørn prøvde:

- Zoo Code regnet kostnaden som 0. Oppsettet ble skrevet da containeren
  startet, før nøkkelen til Opper fantes, så alle fire profilene fikk
  pris 0, og taket på kostnad talte ingenting. Nå skriver tjeneren
  oppsettet på nytt når modellene fra Opper kommer første gang
  (`main.rs`). Prøvd i en egen container: pris 0 før nøkkelen, riktige
  priser 30 sekunder etter at den ble lagt i mappen. Den ekte og
  prøve-Blogeditor er startet på nytt og har prisene.
- `cargo test` (22).

Gjort 19.12.2026, kl. 17, etter at Jørn valgte én visning, mot
prøve-Blogeditor (`:8512`) i et hodeløst vindu:

- Modusknappen er borte. Grepet står ved avsnittet musen er over, og et
  avsnitt dratt i grepet ble flyttet, og angret med Ctrl+Z.
- Linjen over et valgt bilde har «Rediger bildet». Verktøyet viser
  bildet rotert og speilvendt mens man velger.
- Det fremhevede bildet (1600 × 1000) rotert mot høyre og beskåret til
  4:3: WordPress laget et nytt bilde på 1000 × 750, rotert samme vei som
  visningen. Endringene er forkastet og bildet slettet etterpå.
- `npm test` (87) og `svelte-check` (0 feil).

Gjort 19.12.2026, kl. 17.15, etter skjermbildet fra Jørn: «+» sto under
grepet, utenfor blokken, så grepet forsvant før musen nådde den. Nå står
«+» og grepet på første linje av blokken, og `/`-menyen har «Tekst».
Prøvd i et hodeløst vindu: musen fra avsnittet til «+», og «Tekst» ga et
nytt avsnitt å skrive i. Endringene i prøveinnlegget er forkastet.

Gjort 19.12.2026, kl. 17.30, lys, kontrast og filtre:

- Det fremhevede bildet (1600 × 1000) rotert mot høyre, lys 130 % og
  svart-hvitt i prøve-Blogeditor: et nytt bilde på 1000 × 1600 i
  mediebiblioteket, grått, lysere og rotert som visningen. Forkastet og
  slettet etterpå.
- Den ekte Blogeditor henter en bildefil fra `kode15.no` på 0,07 s.
- `cargo test` (23), `npm test` (87) og `svelte-check` (0 feil).

Gjort 19.12.2026, kl. 17.40, sporene under «Aktuelt»:

- I prøve-Blogeditor: fanen «På huset» uten kategorien i WordPress viste
  «ingen innlegg ennå». «Nytt innlegg i På huset» laget kategorien med
  `pa-huset` og la det nye innlegget i den. Utkastet sto under «På
  huset», i «Alle» med merket «På huset», og ikke under «Uten spor».
  Utkastet, kategorien og arbeidskopien er slettet etterpå.
- `npm test` (87) og `svelte-check` (0 feil).

Gjort 19.12.2026, kl. 17.50, på `kode15.no`, etter at Jørn ba om det:

- Jørns innlegg «NYE WEB SIDER FOR KODE15» (354) var publisert, men sto
  i «Ukategorisert», så `/aktuelt/` viste det ikke. Siden henter bare
  `kommende-arrangementer` og `pa-huset`.
- «Prøve fra Blogeditor» (366) er publisert i «På huset» gjennom
  Blogeditor, som Jørn, og vises under «På huset» på `/aktuelt/`. Det
  står publisert med vilje, så Jørn kan prøve videre. Det slettes når han
  sier fra.

Gjort 19.12.2026, kl. 18, etter at Jørn syntes sporene var fomlete:
fanene i lista er byttet med to kolonner, og kategoriknappene øverst i
innlegget med en bryter for sporet. Bryteren bytter sporet og tar bort
standardkategorien. Prøvd i prøve-Blogeditor: «Nytt arrangement» ga et
innlegg i det sporet, bryteren flyttet det til «På huset», og etter
lagring sto det i kolonnen «På huset». Utkastet og kategoriene er
slettet etterpå.

Gjort 21.12.2026, testrapport 1 fra Jørn (20.12):

- `kode15.no/aktuelt/`: AKTUELT har ingen undermeny, toppen er «Livet
  på Kode 15» uten knapp, og innleggene står i to faner som på Møterom:
  «Arrangementer / Kommende aktiviteter» og «På huset / Våre historier».
  Gjort i `wordpress-kode15-no` (`innhold/aktuelt.html`, b7d4962).
- Lista i Blogeditor har faner igjen, men tydelig atskilt, og uten «Uten
  spor». Nye innlegg lages bare i et spor, og et innlegg uten spor kan
  ikke lagres. Prøvd mot `kode15.no` uten å skrive dit: fanene telte 3,
  0 og 1, og «Lagre utkast» på et nytt innlegg uten spor ga «Velg spor
  øverst i innlegget …» og sendte ingenting. Arbeidskopien er ryddet bort.
- «NYE WEB SIDER FOR KODE15» (354) har fått sporet «Kommende
  arrangementer» (teksten ser fram mot 2027), og står under Arrangementer
  på `/aktuelt/`. «Hei, verden!» (1), eksempelet fra WordPress, har
  fått «På huset» og er gjort om til utkast (Jørn), så det ikke vises.
- Flytte til det andre sporet og «Nytt innlegg fra dette» er prøvd i
  vinduet mot innlegg 354 med «Behold teksten»: flyttingen ble forkastet
  og kopien slettet, og ingenting ble lagret i WordPress. Omskrivingen
  hos Redaktøren er ikke prøvd med modell ennå. `/api/oppdrag` avviser en
  agent som ikke finnes.

Gjort 24.12.2026, e-post til Autoblog, etappe A:

- `test/wordpress/prov-epost.sh` holdt (30 linjer). Vekkingen slipper
  inn bare gjennom rutr fra nettet til epost. Den avvises fra verten,
  fra en innlogget bruker som setter `X-Rutr-Drengr` selv, fra en annen
  container på nettet til Blogeditor og fra en prosess i containeren,
  der agentene kjører. Gjennom ruten når epost bare
  `POST /epost/ny-post`. Et brev med tre vedlegg sto i tilstanden, ble
  lest, vedleggene ble hentet én gang, og brevet ble lagt bort og
  kvittert. `prov-bro.sh` holdt etter at liksom-rutren fikk et tredje
  nett.
- I et vindu mot sandkassen: stripen viste «Julelunsj på huset», og
  dialogen avsender, vedlegg og tekst. «Start Autoblog» lastet de to
  bildene opp til prøve-WordPress, la innlegget i «På huset» og startet
  samtalen på tre sekunder. Autoblog brukte Tekst og Bilde, lagret
  «Julelunsj i kantina» som utkast etter 1 minutt og 49 sekunder for
  $0,39, og sa hva som måtte sjekkes. Bildene var fargeflater laget av
  prøven. Autoblog tok dem ut og satte en plassholder, som reglene
  sier. Utkastet, bildene, vedleggene, samtalen og linjen i loggen er
  slettet etterpå.
- Satt i drift 24.12.2026 kl. 12.54 (`healthz` ok). I drift: vekkingen
  fra `epost` gjennom rutr-gateway ga 202, og en annen sti samme vei
  404. Med `X-Rutr-Drengr: epost` satt selv ga vekkingen 403 fra verten,
  fra `blogeditor.kode15.app` og fra en prosess i containeren.
  Fra kl. 13.36 er postboksen slått på hos epost, og Blogeditor leste
  de to brevene som lå der.
- Prøvd med et ekte brev og et fotografi 24.12 kl. 13.39 (se «Det som
  gjenstår», punkt 6).

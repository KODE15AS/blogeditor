# Konseptet fra Jørn: Dual-Mode Blog Editor

Kilde: Word-dokumentet «2026 12 15 Drengr Blogeditor for wordpress site
kode15», gitt av Jørn i chat 0 den 15.12.2026 (SHA-256
`c3283ee6a3165a4f65c6d11eeac86c2f9964339a2287a8fd24b82e7d54915b56`).
Teksten under er dokumentet uendret, satt i Markdown.

Dette er utgangspunktet, ikke spesifikasjonen. Det som er endret etter
grillen samme dag, står under «Avklart» i
[`handover/HANDOVER.md`](../handover/HANDOVER.md): én editor-motor i stedet
for to, ingen Tailwind, og stilen hentes fra WordPress-temaet som standard.

---

## Teknisk spesifikasjon: Dual-Mode Blog Editor (Svelte 5 / TypeScript / WordPress)

### 1. Kjernearkitektur og State (Single Source of Truth)

- Stack: Svelte 5 (Runes: `$state`, `$derived`), TypeScript, Tailwind CSS /
  CSS Custom Properties.
- Kanonisk datamodell: Strukturert direkte etter WordPress Core-blokker
  (`core/paragraph`, `core/heading`, `core/image`, `core/gallery`,
  `core/quote`). Hver blokk har en unik `id`, `name` og `attributes`
  (inkludert WP-standarder som `id` for media, `url`, `alt`, `caption`,
  `align: none | left | center | right | wide | full`, `sizeSlug`).
- Tilstandssynkronisering: Begge editorer leser fra og skriver til det samme
  reaktive kanoniske JSON-treet via dedikerte, tapsfrie adaptere.

### 2. De to UI-modusene (Sømløs veksling)

Brukeren veksler mellom to spesialiserte arbeidsflater oppå samme
datagrunnlag uten sidelasting:

- Tekstmodus (Edra / TipTap):
  - Formål: Sammenhengende skriving, typografi og inline-formatering uten
    synlig syntaks/kode.
  - UX-prinsipp: Minimalistisk flate med flytende boblemeny ved
    tekstmarkering og `/`-kommandoer. Bilder vises i kontekst med diskret
    verktøylinje for grunnleggende justering.
- Bildemodus (Editor.js):
  - Formål: Visuell komposisjon, bildeflyt, gallerier og strukturering av
    hele artikkelen.
  - UX-prinsipp: Rene, adskilte kort/blokker med dra-og-slipp-rekkefølge og
    utvidet visuell kontroll over bildestørrelse, beskjæring/utsnitt,
    bildejustering mot tekst og bildetekster.

### 3. Toveis WordPress-integrasjon

- Parsing (WP → App): Bruk `@wordpress/block-serialization-default-parser`
  for å konvertere eksisterende WordPress `post_content` direkte inn i det
  kanoniske JSON-treet.
- Serialisering (App → WP): Egen TypeScript-serialiserer som konverterer det
  kanoniske JSON-treet til gyldig WordPress Gutenberg blokk-markup
  (`<!-- wp:block-name {json-attributes} -->...<!-- /wp:block-name -->`) for
  lagring via `/wp-json/wp/v2/posts`.
- Mediehåndtering: Direkte opplasting til `POST /wp-json/wp/v2/media`.
  Returnert `media_id` og genererte størrelses-URL-er (`sizeSlug`) lagres
  umiddelbart i den kanoniske bildeblokken.

### 4. Felles CSS og «Settings UI»

- Design Tokens: All visuell styling (typografi, farger, avstander,
  maksbredder for wide/full bilder, kantlinjer, og blokk-spacing) styres
  utelukkende gjennom CSS Custom Properties (`--editor-*`) på
  rot-containeren.
- Isolering og konsistens: Både Edra og Editor.js overstyres til å konsumere
  nøyaktig de samme CSS-variablene. Det skal ikke finnes hardkodede stiler
  inne i editorkomponentene.
- Sentralt Settings UI: Et dedikert innstillingspanel i grensesnittet
  manipulerer disse CSS-variablene i sanntid (med lagring til JSON/DB), slik
  at endringer i skriftstørrelse, linjehøyde, bildeavstand eller fargetema
  slår likt ut i både Tekstmodus, Bildemodus og på publisert WordPress-side.

# Lista over modeller, mellomlageret og meldingen ved omstart — resultat

Dato: 5.12.2026. Prøvd mot det kjørende Ravnkodr på raven, gjennom
API-et og gjennom flaten i et hodeløst vindu (`test/vindu.mjs`) over
Tailscale-adressen, mot prøveprosjektet `Ravnkodr/2026-12-04-prove-web`.

Grunnlaget er fire ting Jørn ba om 5.12.2026: en liste over modeller å
velge i (Opper har over tusen), at velgeren leser hva Opper tillater,
mellomlager for å få ned kostnad og ventetid, og at «Tjeneren svarte
502» ikke blir stående etter en omstart.

## Det som ble bygget

- **Lista di** (`data/innstillinger.json`, feltet `modeller`) er
  modellene Jørn velger mellom. Startlista står i `hugr/agenter.json`
  (`modeller`) og gjelder til han har laget sin egen. Modellen til et
  trinn står alltid i lista.
- **Fanen «Modeller»** i Innstillinger (`flate/src/Innstillinger.svelte`):
  øverst lista, med «Fjern». Under den katalogen hos Opper med søk,
  valg av produsent og valg av hvem som kjører modellen: produsenten
  selv (112 modeller), Opper velger leverandør (129) eller alle (1195).
  Treffene står per produsent, nyeste først, og høyst 120 vises om
  gangen.
- **Fanen «Valg»** har en nedtrekksliste per trinn med modellene i
  lista, i stedet for tekstfeltet som bare viste Anthropic.
- **Det Opper sier om hver modell** (`tjener/src/innstillinger.rs`):
  produsent, leverandør, utgave («priority», «flex»), når den kom, når
  den tas ut, fart og kvalitet, og om Opper slipper den gjennom. Det
  hentes fra `/v3/models?include=policy&type=llm`, ved siden av lista
  agentene bruker (`/v3/compat/models`).
- **Sperrede modeller** kan ikke legges i lista eller velges for et
  trinn, og tjeneren avviser dem ved lagring.
- **Mellomlager** (`tjener/src/hugr.rs`): `supportsPromptCache` er på
  for modellene fra Anthropic. Prisene for å lese fra og skrive til
  mellomlageret følger med for alle modeller som har dem.
- **Tillegget for lange kall** følger med i profilen
  (`longContextPricing`) og vises i Innstillinger. Det ble funnet under
  prøvingen, se under.
- **Meldingen ved omstart** (`flate/src/App.svelte`, `flate/src/api.ts`):
  et svar 502 til 504 uten melding fra tjeneren regnes som brudd, ikke
  som feil. Den faste avlesningen viser en gul melding nederst etter to
  svar som uteblir, og den går bort av seg selv.

## Det som ble prøvd

| Prøve | Resultat |
| --- | --- |
| `cargo test` | 10 av 10. |
| `npx svelte-check` | 0 feil, 0 advarsler. |
| `GET /api/modeller` | 1195 modeller. Alle har produsent. 112 kjøres av produsenten selv, 129 er samlinger, 81 er fra Anthropic. |
| Fanen «Modeller» åpner | Tre modeller i lista, alle merket med trinnet sitt. «Fjern» er sperret for alle tre. |
| Søk «gemini flash» | 8 hos produsenten selv, 67 med alle leverandører. |
| Søk «gpt5.5» (uten bindestrek) | Finner `openai/gpt-5.5` og `openai/gpt-5.5-pro`. |
| Søk «llama» hos produsenten selv | 0 treff, og lenken «Vis alle 32 med andre leverandører». |
| Produsent «Mistral AI», «Opper velger leverandør» | 13 samlinger. |
| Legg til `gemini/gemini-3.5-flash-lite`, velg den for Rask, lagre | Lagret. Tenkenivået ble satt til «Modellens eget», fordi modellen ikke har nivåer. Profilen `ravnkodr-rask` fikk modellen og `supportsPromptCache: false`. |
| «Fjern» for en modell et trinn bruker | Sperret, med grunnen i hjelpeteksten. |
| Samtale hos Spør med Gemini 3.5 Flash-Lite | Tre kall og to filer lest på under 20 sekunder. Zoo Code regnet 6078 tokens som lest fra mellomlageret i kall to. |
| Samtale hos Spør med Claude Haiku 5.5, mellomlager på | Ferdig på om lag 20 sekunder. Kall to leste 11 306 av 17 292 tokens fra mellomlageret, kall tre 17 288 av 17 902. |
| Sett tilbake: Haiku for Rask, fjern Gemini, lagre | `data/innstillinger.json` er lik den før prøven, bortsett fra det nye feltet `modeller`. |
| Stopp containeren mens vinduet er åpent | Vinduet fikk 502 fra Tailscale. Den gule meldingen kom etter 4 sekunder. Den røde meldingen kom ikke. |
| Start containeren igjen | Meldingen gikk bort av seg selv innen 6 sekunder. |

## Mellomlageret: det som ble målt mot Opper

Tre like kall rett etter hverandre med 17 600 tokens inn, først uten og
så med merket Zoo Code setter (`cache_control`):

| Modell | Uten merke | Med merke |
| --- | --- | --- |
| Claude Haiku 5.5 | Ingen gjenbruk. $0,00177 per kall. | Første kall $0,00221 (skriver), de neste $0,00018 (leser). |
| GPT-5.4 nano | Gjenbruker av seg selv fra kall to. | Samme. Merket har ingen virkning. |
| Grok 4.3 | Gjenbruker av seg selv. | Samme. |
| Mistral Small | Gjenbruker av seg selv. | Samme. |
| Gemini 3.5 Flash-Lite | Gjenbruker av seg selv: $0,00334, så $0,00114. | Lager et eget lager: første kall $0,00460 og dobbelt så mange tokens inn, så $0,00034. |

Derfor settes merket bare for Anthropic. De andre gjenbruker starten av
samtalen uten det, og hos Gemini koster det første kallet mer med
merket. I en samtale flytter merket seg for hvert kall, så Gemini ville
betalt for å skrive lageret hver gang.

Med 143 000 tokens inn (Haiku) tok et kall 2,1 til 2,9 sekunder uten
mellomlager, og 1,9 til 2,0 sekunder når det leste fra mellomlageret.
Det meste av gevinsten er kostnad, ikke ventetid.

## Funn

- **Claude Haiku 5.5 koster fem ganger så mye når et kall har over
  100 000 tokens inn.** Det gjelder også det som leses fra og skrives
  til mellomlageret. Opus og Sonnet har ikke tillegget. 139 modeller hos
  Opper har et slikt tillegg, GPT-5.5 for eksempel dobbel pris inn over
  272 000. Tillegget står nå i Innstillinger og i profilen Zoo Code
  regner kostnad fra.
- **En samling koster ti prosent mer enn produsenten selv.**
  `claude-opus-5-5` koster $4,40 og $22, `anthropic/claude-opus-5-5`
  $4 og $20.
- **Ingen modell er sperret i dag.** De 48 modellene Opper sier ikke er
  med i avtalen, står heller ikke i lista agentene bruker.
- **To foreldreløse prøvevinduer** (`s9` og `s10`) fra tidligere i dag
  sto fremdeles åpne mot Ravnkodr. De er lukket.

## Avvik

- **Zoo Code regner kostnaden litt for lavt når mellomlageret skrives.**
  Opper oppgir det som er skrevet i `prompt_tokens_details`, og Zoo Code
  leser det ikke derfra. Tillegget på 25 prosent for å skrive kommer
  ikke med. I prøven med Haiku viste Zoo Code $0,0025 for samtalen, og
  regnet etter prisene til Opper var den om lag $0,0030. Uten
  mellomlager ville den kostet om lag $0,0051. Taket på kostnad teller
  tilsvarende lavt.
- **Prøven med 143 000 tokens kostet om lag $0,32**, mer enn ventet,
  fordi tillegget for lange kall ikke var kjent da den ble kjørt.

## Ikke prøvd

- **En sperret modell.** Reglene for modelltilgang hos Opper er ikke
  slått på, så ingen modell er sperret. Koden som leser svaret er prøvd
  med enhetsprøver, ikke mot en virkelig sperring. Av verdiene Opper
  bruker for hvem som sperrer, er bare «entitlement» sett.
- **Tillegget for lange kall i Zoo Code.** Profilen har det, og Zoo Code
  leste profilen. Det er ikke kjørt en samtale på over 100 000 tokens
  for å se at kostnaden regnes riktig.
- **Mellomlageret med Opus og Sonnet.** Prøvd med Haiku. Reglene er de
  samme hos Anthropic, men det er ikke målt.
- **Mellomlageret med en samling.** Opper kan velge en annen leverandør
  for neste kall, og da treffer ikke lageret. Startlista bruker
  `anthropic/…`, ikke samlingene.
- **Andre modeller enn Gemini 3.5 Flash-Lite og Claude i en samtale i
  Zoo Code.** At en modell står hos Opper med verktøy, sier ikke at den
  følger reglene til agentene like godt.
- **Ventetiden for Toppen og Arkitekt.** Den lange ventetiden Jørn så
  5.12.2026, kom av at Toppen ga oppgaven til Arkitekt med Opus og høyt
  tenkenivå. Mellomlageret endrer lite på det. Modellen og tenkenivået
  for trinnet Sterk er det som virker, og det kan nå velges i lista.

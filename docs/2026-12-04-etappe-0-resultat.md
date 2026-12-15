# Etappe 0: grunnlaget er prøvd

4.12.2026, Chat 1. De fire spørsmålene i `2026-12-04-utviklingsskisse.md`
er prøvd i en engangscontainer på raven: code-server 4.140.0 med Zoo
Code 3.98.3, styrt fra en hodeløs Chromium (`test/vindu.mjs`). Alle
fire fikk ja.

| Spørsmål | Svar | Følge |
|---|---|---|
| 1. Virker det blanke UI-et på 3.98.3? | Ja | Ravnkodr bygges på 3.98.3. |
| 2. Trengs `llm-vask`? | Nei | Zoo Code peker rett på Opper, slik normen sier. |
| 3. Følger historikken Prosjektet? | Ja | Lageret settes per Prosjekt. Agentene importeres ved hver oppstart. |
| 4. Starter Ravnkodr et Prosjekts container fra innsiden? | Ja | `~/dev` monteres på samme sti som på raven. |

## 1. Det blanke UI-et

Alle tekstene og velgerne Cadifai retter i 3.87, finnes i 3.98.3, med
to unntak: hintet i promptfeltet har fått nye variabelnavn, og
historikkfilteret er bygget om. Hintet treffes nå med et mønster.
Filteret er ikke rettet: det står i historikkvisningen og er ikke i
veien.

Rettingene er flyttet fra oppstarten til bygget
(`hugr/blankt-ui.py`). Bygget feiler når en retting ikke treffer. I
Cadifai kjøres de ved hver oppstart, og en bom merkes ikke.

To innstillinger Cadifai importerer, finnes ikke i 3.98.3
(`alwaysAllowBrowser` og `todoListEnabled`). Zoo Code hopper over dem
og sier fra i loggen.

## 2. `llm-vask`

Prøvd med lytteren `test/lytt.py`, som sender alt uendret til Opper og
skriver ned hvert kall:

- **Verktøyskjemaene godtas.** Zoo Code sender 13 verktøy med strenge
  skjemaer. Ett av dem har `minItems`, som Opper avviste for Claude i
  november. Nå svarer Opper 200 for Claude Haiku 5.5, Grok 4.3 og
  GPT-5.6 Luna.
- **Samtalen er gyldig etter feil.** Lytteren svarte 500 tre ganger på
  rad etter et verktøysvar. Zoo Code sendte samme samtale på nytt, uten
  doble verktøysvar, og oppdraget ble fullført. Det var dette som låste
  samtaler i Cadifai.

Ikke prøvd: de sterke modellene, lange samtaler og tenkenivå. Kravet om
bare verktøykall, som `llm-vask` også gjør for Forklar i Cadifai, har
Ravnkodr ikke bruk for.

## 3. Historikk og agenter

- **Lageret følger innstillingen.** Med `customStoragePath` satt til
  `~/dev/<repo>/data/zoo` havnet samtalene der. Etter bytte til et annet
  Prosjekt lå den nye samtalen i det nye lageret, og det første var
  urørt.
- **Egne moduser følger lageret, ikke Ravnkodr.** Fila med modusene
  ligger i `data/zoo/settings/`. Modusene kommer likevel med til hvert
  Prosjekt, fordi Zoo Code importerer dem fra Ravnkodr ved hver
  oppstart.
- **Reglene er felles.** Regler i `~/.roo/rules/` og
  `~/.roo/rules-<modus>/` i containeren gjaldt i begge Prosjektene.
- **Repoet får ingen filer fra Zoo Code.** Det eneste nye i
  arbeidskopien utenom det agenten skrev, var `data/`.

## 4. Containere fra innsiden

Ravnkodr bygget, startet og stoppet en container fra en Compose-fila i
arbeidskopien, med `./` montert inn. Docker leste stien på raven, og
fila containeren skrev, sto i arbeidskopien.

Filer en Prosjekt-container skriver som root, eies av root i
arbeidskopien. Det er som ellers med Docker.

## Funn underveis

- **Gamle vinduer lever videre.** code-server lar utvidelsene til et
  vindu som er lastet på nytt, leve en stund. De så kommandoene fra
  tjeneren, og et oppdrag som havnet der, startet aldri. Nå utfører bare
  det nyeste vinduet kommandoer.
- **Containere når ikke raven.** Brannmuren på raven stopper kall fra
  en container til en port på verten. Lytteren kjører derfor inne i
  containeren.
- **Kunngjøringen ved ny versjon** dekker flaten til den er lukket.
  Id-en som skjuler den, følger versjonen og leses nå ut av Zoo Code i
  bygget.

## Åpent

- **Opper-nøkkelen er Cadifais.** Ravnkodr bør få sin egen, så forbruket
  kan skilles.

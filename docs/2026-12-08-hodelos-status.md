# Arbeid uten åpent vindu: status 8.12.2026

Zoo Code arbeider bare mens et nettleservindu har editoren åpen. Jørn
kaller det en alvorlig begrensning (8.12.2026). Dette er hva som er nytt
siden gjennomgangen 4.12.2026
(`2026-12-04-zoocode-orkestrering-gjennomgang.md`), og hva som bør
prøves.

Alt her er lest hos Zoo Code og i containeren 8.12.2026. Ingenting er
kjørt.

## Kort

Zoo Code har ikke gitt ut noe som heter hodeløs kjøring. Men utgaven
Ravnkodr kjører (3.98.3), har alt kode for å starte en oppgave og sende
meldinger uten at visningen er åpen. Ravnkodr bruker ikke den veien. Om
den holder, har ingen av oss prøvd.

## Det som er nytt hos Zoo Code

| Hva | Status 8.12.2026 |
|---|---|
| Siste stabile | 3.100.0 fra 5.12.2026. Ravnkodr kjører 3.98.3. Endringsloggen har ingenting om kjøring uten vindu. Den har rettelser for minnebruk i lange samtaler. |
| Forhåndsutgave | 3.101.100840 fra 6.12.2026. Ikke lest. |
| API-et til utvidelsen (`src/extension/api.ts`) | Likt i 3.98.3, 3.100.0 og `main`. Det som sto som «3.99, ikke kontrollert i 3.98.3» 4.12, er altså i 3.98.3. Bekreftet i fila som er installert i containeren. |
| CLI-en (`apps/cli`) | Uendret: `@roo-code/cli` 0.1.17, installasjonsskriptet peker på Roo Codes repo, og Zoo Code gir den ikke ut. Den rettes fortsatt (en feilretting er åpen fra 7.12.2026). Leverandørene er de samme fem. OpenAI-kompatible endepunkter, som Opper er for oss, er ikke blant dem. |
| Zoo Codes egen CLI («Zoo CLI stack», seks PR-er fra august) | Stoppet opp. Den første ([#1150](https://github.com/Zoo-Code-Org/Zoo-Code/pull/1150)) er åpen og sist rørt 21.11. De neste (#1158 til #1162) ble lukket 26.9 uten å bli tatt inn. |
| Fjernstyring ([#2014](https://github.com/Zoo-Code-Org/Zoo-Code/pull/2014)) | Lukket 21.11 uten å bli tatt inn. |
| Styring av oppgaver gjennom API-et ([#1557](https://github.com/Zoo-Code-Org/Zoo-Code/pull/1557)) | Åpen, med krav om endringer. |
| Deloppgaver samtidig ([#2787](https://github.com/Zoo-Code-Org/Zoo-Code/pull/2787), [#2506](https://github.com/Zoo-Code-Org/Zoo-Code/pull/2506)) | Åpne. Gjelder samtidighet, ikke vinduet. |

## Det koden i 3.98.3 sier

- **`startNewTask` kan hoppe over fokuset.** Andre argument er
  `{ focusSidebar: false }`. Kommentaren i koden sier at de som kaller
  over IPC-sokkelen, utelater fokuset fordi en visning som ikke starter,
  ellers stopper hele oppstarten. Sokkelen (`ROO_CODE_IPC_SOCKET_PATH`)
  bruker dette selv. Den er ikke slått på i Ravnkodr.
- **`sendMessage` har en egen vei «in headless/sandbox flows»:** er
  visningen ikke startet, går meldingen rett til oppgaven.
- **Ravnkodr bruker veien som trenger vinduet mest.** `oppdrag` i
  `hugr/oppstart-extension/extension.js` kaller `startNewTask` med
  `newTab: true`. Da ber Zoo Code arbeidsbenken om å lukke fanene og
  åpne en ny, og arbeidsbenken bor i nettleseren.
- **«Background editing» står på i Ravnkodr**
  (`experiments.preventFocusDisruption` i `tjener/src/hugr.rs`). Cadifai
  målte minuttakt med skjult fane mens den sto av. Med den på er det
  ikke målt.

## Det som gjelder code-server

- Zoo Code kjører i en prosess code-server starter når en nettleser
  kobler seg til (`extensionHost`). Uten at noen har koblet seg til,
  finnes det ingen prosess å kjøre i.
- code-server 4.140.0 har `--reconnection-grace-time`, som sier hvor
  lenge prosessen lever etter at nettleseren er borte. Ravnkodr setter
  den ikke.
- **Sett i containeren 8.12.2026 kl. 11.15:** tre slike prosesser. Én
  var 24 timer og 55 minutter gammel, fra da containeren ble startet
  7.12. De to andre var 23 og 13 minutter. Hvem som eier den eldste, er
  ikke undersøkt: det kan være prøvevinduet fra 7.12, som ble stoppet
  etter fem minutter, eller en fane Jørn har hatt åpen. Er det
  prøvevinduet, lever prosessen lenge uten vindu, og da er spørsmålet
  bare om Zoo Code arbeider i den.

## Bør prøves, i denne rekkefølgen

Mot `Ravnkodr/2026-12-04-prove-web`, og mens Jørn ikke arbeider i
Ravnkodr: prøvene bytter Prosjekt.

1. **Start en oppgave i vinduet og lukk vinduet.** Går den ferdig? Mål
   tiden mot samme oppgave med vinduet åpent. Dette er det Jørn
   merker: lukke PC-en mens agentene arbeider.
2. **Det samme med skjult fane** i stedet for lukket vindu.
3. **Start en oppgave uten vindu:** `startNewTask` uten `newTab` og med
   `focusSidebar: false`, fra utvidelsen til Ravnkodr, i en prosess som
   lever etter at vinduet er lukket.
4. **IPC-sokkelen** (`ROO_CODE_IPC_SOCKET_PATH`), hvis 3 ikke holder.
5. **CLI-en bygget fra kilden.** Bare hvis 1 til 4 ikke holder: den når
   ikke Opper uten endringer.

Holder ingen av dem, er den sikre veien at Ravnkodr selv holder en
hodeløs Chromium åpen i containeren mens en oppgave går. Det er det
`test/vindu.mjs` gjør, og det har virket i alle prøvene siden 4.12.
Prisen er minnet til en nettleser.

## Ikke undersøkt

- Om løkken som driver en oppgave, venter på svar fra visningen for
  hvert steg. Det avgjør prøve 1 og 2.
- Om spørsmål til brukeren og godkjenninger går gjennom visningen når
  alt er godkjent på forhånd.
- Hva 3.101 endrer.

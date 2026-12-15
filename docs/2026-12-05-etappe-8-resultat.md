# Etappe 8: alle repoene, som i Cursor — resultat

Dato: 5.12.2026. Prøvd mot det kjørende Ravnkodr på raven, gjennom
API-et og gjennom stripen i et hodeløst vindu (`test/vindu.mjs`).

## Det som ble bygget

- **Velgeren** har to nivåer: Prosjektgruppe og Prosjekt, med søk,
  piltaster og merker for «åpent», «kjører» og «ikke klonet».
- **Prosjektgruppene** er kontoene GitHub-appen `kode15-raven-git` er
  installert på. 5.12.2026 er det sju: Cadifai, Cadifai-KONFIG,
  Cadifai-SKAPE, KODE15AS, KODE15science, KODE15studio og Ravnkodr, med
  52 repoer som ikke er arkivert.
- **Arbeidskopien** er den i `~/dev`, kjent igjen på adressen til
  `origin`. Mangler den, klones repoet dit med SSH-adressen fra norm
  «cursor».
- **Containeren** følger regelen i `handover/HANDOVER.md`, etappe 8.
- **Sletting** har ett spørsmål, «Er du sikker?», med Avbryt og OK.
- **Samtalene** ligger i `data/samtaler/<mappe>` hos Ravnkodr.
- **Agentene** bygger selv: Verifiserer har fått verktøyet `bygg`, og
  reglene sier når det brukes.
- **Tjeneren gjør arbeidet ferdig** selv om nettleseren mister
  forbindelsen, og stripen venter da på resultatet.

## Prøvd

| Hva | Resultat |
|---|---|
| Gruppene og Prosjektene i hver | 7 grupper, 52 repoer. `Bitwarden`, `MariaDB` og `Cadifai` ble funnet i mappene `bitwarden`, `mariadb` og `cadifai`. |
| Åpne en Drengr i drift (`mcp-import` [Slettet 15 des 2026 v Jørn], `web-gateway`) | Merket «i drift». Samme container og samme starttid før og etter, også etter at Prosjektet ble forlatt. Ikke koblet til `ravnkodr_web`. |
| Bytte fra et Prosjekt startet i Ravnkodr | Containeren til det forrige ble stoppet. Ingen andre containere på raven endret seg. |
| Åpne det igjen | Containeren ble startet igjen av seg selv, og websiden kom tilbake. |
| Åpne et repo uten arbeidskopi (`KODE15studio/mal-nybegynner`) | Klonet til `~/dev` på 6 sekunder, eid av `cadify`, med `git@github-kode15:…` som `origin`. `git fetch` virket både fra raven (SSH) og i Ravnkodr (HTTPS med token). Klonen er fjernet etter prøven. |
| Åpne et Prosjekt som ikke kjører | Ingenting startet. Ruten til høyre viste «Containeren er ikke startet» med knappen «Bygg og start». |
| Nytt Prosjekt i org `Ravnkodr` gjennom velgeren | Repo, arbeidskopi og første push. |
| «Bygg og start» i ruten | Containeren startet, og websiden kom opp under `/web/`. |
| Verktøyet `bygg` (kalt rett mot MCP-tjeneren) | Uten endring: containeren sto. Med endring: ny container, og det gamle imaget var borte. |
| Sletting gjennom velgeren | Avbryt slettet ingenting. OK fjernet containeren og imaget, slettet repoet hos GitHub og la arbeidskopien og samtalene i papirkurven. |
| «Stopp containeren når jeg bytter Prosjekt» | Valget slås av og på i panelet for containeren. |
| Et Prosjekt i drift i ruten til høyre | `web-gateway` viste Drengr-katalogen i en ramme, og lista med de tolv adressene fra README. |
| Ravnkodr åpnet i Ravnkodr | Merket «i drift». Både `bygg` og «Stopp» ble avslått med en forklaring. |
| Avslag | Sletting uten bekreftelse, en gruppe appen ikke er installert hos, og token for et repo utenfor gruppene. |
| Samtalene fra før | Flyttet fra `data/zoo/` i prøveprosjektet til `data/samtaler/` ved oppstart. |

Etter prøvene var alle containerne på raven de samme som før, med
samme ID. Unntaket er Ravnkodr selv, som ble bygget på nytt.

## Feil som ble funnet og rettet

- **Arbeidet ble avbrutt når forbindelsen falt.** Da et nytt Prosjekt
  ble laget fra vinduet på raven, falt forbindelsen midt i, og tjeneren
  stoppet der den sto: repoet fantes hos GitHub, men ble ikke åpnet.
  Tjeneren gjør nå arbeidet ferdig uansett. Forbindelsen falt fordi
  Chromium på raven avbryter kall når Docker endrer nettene på samme
  maskin. Fra en annen maskin skjer ikke det, men et brudd i Tailscale
  ville gitt samme feil.
- **Zoo Code ga opp et MCP-kall etter ett minutt.** En bygging tar
  lengre tid. Fristen er satt til 30 minutter.

## Ikke prøvd

- **Et helt oppdrag med de nye reglene.** At Toppen ber Verifiserer
  bygge når sjekken er grønn, er ikke kjørt. Verktøyet er bare kalt
  direkte.
- **Nytt Prosjekt på brukerkontoen KODE15AS gjennom Ravnkodr.** Prøvd
  rett mot GitHub med tokenet til appen: repoet ble opprettet og
  slettet igjen.
- **Sletting utenfor org `Ravnkodr`.** Med vilje.
- **Bygge eller stoppe en Drengr i drift.** Med vilje.
- **Varselet om en arbeidsflate hos Cadifai eller Studio.** Ingen slike
  repoer ble åpnet, fordi det ville lagt en klone i `~/dev`.
- **«Hent»-linjen.** Ingen arbeidskopi lå bak GitHub under prøvene.
- **Et Prosjekt uten `sjekk.sh` gjennom agentene.** Reglene sier hva
  Toppen gjør da, men det er ikke kjørt.
- **Compose-prosjekter som kjører fra en annen mappe** (`skjermsamling`
  kjører fra `~/raven-skjermsamling`). Ravnkodr nekter å bygge da, men
  det er ikke prøvd.

## Verdt å vite

- Norm «container» sier at oppretting og sletting av repoer er kritiske
  handlinger (norm «bestilling»). I Ravnkodr er spørsmålet «Er du
  sikker?» det eneste som står mellom et klikk og slettingen, for alle
  52 repoene. Arbeidskopien kan hentes fra papirkurven. Repoet hos
  GitHub lar som regel en eier gjenopprette det i 90 dager. Det er ikke
  prøvd.
- Norm «container» lister seks kontoer for appen. Org `Ravnkodr` er den
  sjuende og står ikke der.

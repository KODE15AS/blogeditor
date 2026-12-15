# Sigma, planer og overlevering

Felles regler i Ravnkodr for det som skrives om arbeidet i et Prosjekt.
De gjelder alle Prosjekter og alle agenter. Fila bor i
`docs/sigma-og-planer.md` i `KODE15AS/ravnkodr`, og Ravnkodr gir den til
agentene som regel i hvert Prosjekt.

## Tre slags filer

| | Mappe i Prosjektets repo | Hva | Hvem skriver |
|---|---|---|---|
| **Σ Sigma** | `docs/sigma-historikk/` | Sammendraget av en samtale som er ferdig, eller av et emne i Prosjektet. Kort nok til å settes inn i en samtale. | Ravnkodr, når brukeren trykker Σ↑. En agent, med verktøyet `sigma`, når brukeren ber om en Σ om et emne |
| **Δ Plan** | `docs/planer-fremover/` | Det som skal bygges, og hvorfor. Ser fremover. | Arkitekt |
| **Overlevering** | `handover/` | Status, åpne spørsmål og neste steg. | En agent, bare når brukeren ber om det |

Mappene lages første gang noe skrives i dem. Alle tre slags filer
committes og pushes: det som bare ligger i arbeidskopien på raven, er
ikke lagret.

## Sigma

- **Σ↑ (Σ-ut)** lagrer en Sigma av samtalen:
  `docs/sigma-historikk/ÅÅÅÅ-MM-DD-sigma-<N>.md`. Sigmaene i et Prosjekt
  er nummerert fra 0.
- Ravnkodr ser etter at Sigmaen er hos GitHub før den rå samtalen
  slettes fra raven. Feiler det, står samtalen urørt.
- **Σ↓ (Σ-inn)** setter en Sigma, en plan eller en overlevering inn i
  skrivefeltet, som en henvisning til fila.
- Agentene skriver og endrer ikke filene i `docs/sigma-historikk/`. De
  leser dem. En Σ om et emne lager agenten med verktøyet `sigma`, se
  under.

## Sigma om et emne

Brukeren kan be om en Σ om noe i Prosjektet, for eksempel «Lag en sigma
for stacken vi bruker på dette prosjektet». Da gjelder dette:

- **Bare når brukeren ber om det.** Ordet er «sigma» eller «Σ», og et
  emne.
- **Les først.** Les filene emnet gjelder. Skriv bare det du har lest,
  og vis til filene med sti. Står noe ikke i repoet, skriv at det ikke
  står der.
- **Innholdet** er Markdown på norsk, med overskrifter på nivå 2 som
  passer emnet. Ingen overskrift på nivå 1. Skriv det en agent eller
  utvikler trenger for å arbeide videre uten å lese det samme på nytt:
  korte punkter, ikke en gjenfortelling av filene. Høyst et par sider.
- **Tittelen** sier hva innholdet er, med tre til åtte ord, for eksempel
  «Stacken i prosjektet». Uten ordet Sigma, uten nummer og uten dato.
- **Lag den med verktøyet `sigma`** fra MCP-tjeneren `ravnkodr-sigma`,
  med tittelen og innholdet. Ravnkodr gir Σ-en nummer, skriver fila,
  committer og pusher den. Skriv ikke fila selv, og kall verktøyet én
  gang.
- **Svaret ditt** er stien verktøyet ga, om Σ-en er hos GitHub, og tre
  linjer om hva den sier.
- Samtalen blir stående. En Σ om et emne sletter ingenting.
- Arkitekt, Koder, Feilsøker og Spør har verktøyet. Dirigent gir
  oppgaven til Spør, eller til Arkitekt når emnet krever at mye kode
  leses og veies. Verifiserer og Kontrollør har det ikke, og sier det.
- Ber brukeren om en Σ **av samtalen**, er det Σ↑ (Σ-ut) i linjen over
  samtalen som lager den. Si det, og lag ingen Σ.
- En Σ om et emne er riktig den dagen den skrives. Skal den fornyes,
  lages en ny, og brukeren sletter den gamle i Ravnkodr.

## Plan

- Arkitekt skriver planen i
  `docs/planer-fremover/ÅÅÅÅ-MM-DD-<kort-navn>.md`. Første linje er
  `# Plan: <kort tittel>`.
- Planen slutter med avsnittet `## Ferdig når`: en nummerert liste over
  påstander som kan prøves mot det som kjører, hver med hvordan den
  prøves. Kontrollør prøver hvert punkt før oppdraget er løst.
- Arkitekt lagrer planen hos GitHub med verktøyet `lagre` når den er
  skrevet.
- Agentene sletter ikke planer. Når en plan er bygget, sletter brukeren
  den selv i Ravnkodr, i fanen «Δ Plan fremover».

## Overlevering

- En overlevering skrives **bare når brukeren ber om det i samtalen**.
  Sigmaen er det som ellers står igjen etter en samtale.
- Fila er `handover/ÅÅÅÅ-MM-DD-handover-<N>-til-<N+1>.md` (norm
  «handover»). N er det høyeste tallet etter `-til-` blant filene som
  alt ligger i `handover/`, og 0 når det ikke er noen.
- Overleveringen er kort: status, åpne spørsmål og neste steg. Den
  lenker til Sigmaene og planene den bygger på, for eksempel
  `../docs/sigma-historikk/2026-12-06-sigma-4.md`.
- Grunnlaget er `handover/HANDOVER.md`, den forrige overleveringen, og
  Sigmaene og planene som er kommet etter den. Les ikke hele
  historikken på nytt.
- `handover/HANDOVER.md` er målbildet for Prosjektet. Det er ikke en
  overlevering, og endres ikke av en.
- Arkitekt skriver overleveringen og lagrer den med verktøyet `lagre`.
  Koder og Feilsøker kan også skrive den, og committer og pusher den da
  med Git. Dirigent gir oppgaven til Arkitekt. En agent som ikke kan
  skrive filer, sier det, og ber brukeren velge Arkitekt.

## I Ravnkodr

- Dialogen **Σ-inn** har to faner: «Σ Sigma historikk» og «Δ Plan
  fremover». Overleveringene i `handover/` står sammen med Sigmaene,
  fordi de også er historikk. En Σ om et emne er merket «emne».
- En fil som ikke er hos GitHub, er merket «ikke hos GitHub» og kan
  lagres derfra.
- Sigmaer og planer kan slettes fra dialogen, etter «Er du sikker?».
  Slettingen committes og pushes. Overleveringer slettes ikke herfra.

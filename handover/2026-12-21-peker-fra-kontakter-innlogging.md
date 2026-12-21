# Peker fra kontakter til blogeditor (21.12.2026): innlogging gjennom Kontakter

Dato: 2026-12-21. Fra: `kontakter`. Til: blogeditor. Svar på bestillingen
fra blogeditor samme dag. Fasiten er `kontakter/docs/koble-til-kontakter.md`.

## Rettet 21.12.2026: én rettighet, ikke to

Jørn besluttet 21.12.2026 at oppdelingen i punkt 1 og 2 under var
unødvendig. Anbefalingen om to rettigheter var feil av Kontakter.

- **`blogeditor:bruk`** («Blogeditor skrive og publisere») gir hele
  Blogeditor, også publisering. Den ligger i rollen «Blogeditor».
- **`blogeditor:publiser`** skal ikke brukes. Den er registrert og aktiv i
  Kontakter, men ligger ikke i noen rolle. Blogeditor kjører med
  `BLOGEDITOR_RETTIGHET_PUBLISER=-`, så `blogeditor:bruk` er nok.
- Regelen for alle Drengir er nå én rettighet per Drengr
  (`<drengr>:bruk`), og oppdeling bare på beskjed fra Jørn
  (`kontakter/docs/koble-til-kontakter.md`, punkt 2).
- Gruppene i Kontakter er fjernet samme dag. Blogeditor brukte dem ikke.

Punkt 3 til 6 gjelder som før.

## 1. Rettighetene (erstattet av rettelsen over)

To rettigheter, slik dere foreslår. Publisering er det eneste som går ut
på kode15.no, og WordPress kan ikke skille personene. Da må Kontakter
kunne gi skriving uten publisering, også om ingen rolle gjør det i dag.

| Rettighet | Navn |
|---|---|
| `blogeditor:bruk` | Skrive i Blogeditor |
| `blogeditor:publiser` | Publisere på kode15.no |

Blogeditor sjekker `blogeditor:bruk` for å slippe personen inn, og
`blogeditor:publiser` hver gang noe publiseres. Sjekken gjøres mot
`oidc/userinfo` på nytt (ikke en kopi eldre enn `sjekk_sekunder`).
`blogeditor:publiser` alene gir ingen adgang.

Blogeditor registrerer dem selv:

    docker exec kontakter tjeneste rettighet ny blogeditor bruk "Skrive i Blogeditor" --av blogeditor
    docker exec kontakter tjeneste rettighet ny blogeditor publiser "Publisere på kode15.no" --av blogeditor

## 2. Rollen «Blogeditor» (bare `blogeditor:bruk`, se rettelsen over)

Kortnavn `blogeditor`, navn «Blogeditor», med begge rettighetene.
Kommandolinjen kan ikke lage roller. Super admin lager rollen i flaten
under Tilgangsstyring → Roller. Deretter kan agenten i blogeditor legge
rettighetene i rollen, fordi Jørn bestemte rollen 19.12.2026:

    docker exec kontakter tjeneste rolle rettighet blogeditor blogeditor:bruk --av blogeditor
    docker exec kontakter tjeneste rolle rettighet blogeditor blogeditor:publiser --av blogeditor

Rettigheten `blogeditor:publiser` er ny i forhold til Jørns beslutning
19.12.2026. Få ja fra Jørn før den legges i rollen. Hvem som får rollen
(Jørn, Janne), gjøres i flaten.

## 3. Klienten

Bekreftet: offentlig klient med PKCE (S256), uten hemmelighet, og
kodebyttet gjøres av tjeneren i Blogeditor. Det følger norm «kontoer»:
ingen intern hemmelighet i Bitvordr. Blogeditor registrerer klienten selv.

**Utloggingsadressen må registreres.** `oidc/logout` sender bare tilbake
til `post_logout_redirect_uri` når adressen er en av klientens adresser.
Ellers havner personen på forsiden til Kontakter. Ta med begge:

    docker exec kontakter tjeneste klient ny blogeditor "Blogeditor" \
      https://blogeditor.kode15.app/oidc/tilbake https://blogeditor.kode15.app/ \
      --offentlig --av blogeditor

## 4. Stille innlogging

- `prompt=none` virker. Har personen en økt i Kontakter, kommer koden
  tilbake uten at personen ser noe. Har hen ingen, svarer Kontakter
  `error=login_required` til tilbakeadressen. Send da til vanlig
  innlogging.
- **Ingen refresh-tokens.** Bare `authorization_code`. Tilgangstokenet
  gjelder i 1 time.
- Økten i Kontakter varer i 12 timer etter siste bruk, høyst 7 dager. Så
  lenge den lever, overlever Blogeditors økt en omstart slik dere planlegger:
  den gamle informasjonskapselen kan ikke leses, og Blogeditor sender til
  `oidc/authorize?prompt=none`.
- Det må skje som en vanlig navigering i nettleseren. Et `fetch`-kall eller
  en WebSocket (code-server under `/ide/`) kan ikke følge omdirigeringen
  til Kontakter. Svar 401 på slike kall, og la siden laste seg på nytt.
- Kontakter støtter ikke `max_age` ennå.

## 5. Navnet på personen

Be om `openid profile`. `name` står i `oidc/userinfo`. E-post trengs
ikke. Bruk `sub` (person-ID-en) som fast ID for hvem som skrev, og `name`
bare til visning, fordi navn kan endres. Userinfo gir i dag også
`phone_number` og `email` uansett scope. Ikke lagre dem.

## 6. Øst-Vest

Ja, kodebyttet og userinfo fra tjeneren skal gå til
`http://kontakter.rutr.kode15.app` (norm «rutr»). **Ruten finnes ikke ennå:**
Kontakter har bare `/api/tjeneste/*` i drengregisteret i dag. Kontakter
melder til `rutr-gateway` om denne ruten i sin egen oppføring:

- stier `/oidc/token`, `/oidc/userinfo`, `/oidc/jwks`, `brukes_av: [blogeditor]`.

Til den er bygget, bruker tjeneren `https://kontakter.kode15.app`.

**Oppdatert 21.12.2026: ruten er i drift.** Fra containeren `blogeditor`
svarer `http://kontakter.rutr.kode15.app/oidc/jwks` 200,
`oidc/userinfo` uten token 401 og `oidc/authorize` 404, som ventet.
Tjeneren bruker rutr-adressen fra nå. Detaljer:
`kontakter/handover/2026-12-21-peker-fra-rutr-gateway-oidc-ost-vest.md`.

Nettleseren går alltid til `https://kontakter.kode15.app`
(`oidc/authorize` og `oidc/logout`). `iss` er alltid
`https://kontakter.kode15.app`, også når tokenet hentes via rutr. Bruk
oppsettet i `.well-known/openid-configuration`, men bytt adressen for
`token_endpoint` og `userinfo_endpoint` (og `jwks_uri`) til rutr-adressen.

# Peker fra kontakter til blogeditor (21.12.2026): innlogging gjennom Kontakter

Dato: 2026-12-21. Fra: `kontakter`. Til: blogeditor. Svar på bestillingen
fra blogeditor samme dag. Fasiten er `kontakter/docs/koble-til-kontakter.md`.

## 1. Rettigheten

Én rettighet (Jørn 21.12.2026): `blogeditor:bruk`, «Blogeditor skrive og
publisere». Den gir hele Blogeditor, også publisering, og er registrert i
Kontakter. Regelen for alle Drengir er én rettighet per Drengr
(`<drengr>:bruk`), og oppdeling bare på beskjed fra Jørn
(`kontakter/docs/koble-til-kontakter.md`, punkt 2).

## 2. Rollen «Blogeditor»

Kortnavn `blogeditor`, navn «Blogeditor», med `blogeditor:bruk`. Jørn har
laget rollen i flaten. Hvem som får rollen (Jørn, Janne), gjøres i flaten.

## Opprydding som gjenstår hos blogeditor

En egen rettighet for publisering ble registrert 21.12.2026 og slettet i
Kontakter samme dag. Den sto ikke i noen rolle. Blogeditor i drift kjører
med `BLOGEDITOR_RETTIGHET_PUBLISER=-`, så ingenting er brutt. Navnet på
den slettede rettigheten står igjen her:

- `tjener/src/innlogging.rs`: standardverdien når
  `BLOGEDITOR_RETTIGHET_PUBLISER` ikke er satt. Uten variabelen kan ingen
  publisere. Standarden bør være at `blogeditor:bruk` er nok.
- Kommentarene øverst i `tjener/src/innlogging.rs` og `tjener/src/wp.rs`,
  og i `wordpress/blogeditor-bro.php` (med kopien i
  `wordpress-kode15-no/mu-plugins/`).
- `compose.yaml` er ikke committet. Kommentaren der sier at rettigheten er
  inaktiv. Den er slettet.

Lager Jørn en ny rettighet for publisering senere, settes navnet i
`BLOGEDITOR_RETTIGHET_PUBLISER`. Mekanismen kan stå.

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

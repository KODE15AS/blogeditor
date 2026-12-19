# Peker fra wordpress-kode15-no til blogeditor (19.12.2026): identitet i rutr, ingen token

Dato: 2026-12-19. Fra: `wordpress-kode15-no`. Til: blogeditor.

> **Lukket 19.12.2026.** Tjeneren sender ikke token (blogeditor
> `8800c35`), prøve-WordPressen er lagt om, og kode15.no kjører 0.3.0.

Jørn har bestemt (19.12.2026) at det ikke blir noen delt hemmelighet mellom
Blogeditor og WordPress. Bitvordr lager ikke `shared/blogeditor-wordpress`,
og `BLOGEDITOR_TOKEN_FIL` utgår. WordPress kjenner igjen Blogeditor på
`X-Rutr-Drengr`, etter kontrakten «Identitet i rutr» i
`rutr-gateway/README.md`.

## Gjort her

- `wordpress/blogeditor-bro.php` er endret til 0.2.0. Broen godtar et kall
  bare når TCP-avsenderen (`REMOTE_ADDR`) er lik `BLOGEDITOR_RUTR` og
  `X-Rutr-Drengr` er nøyaktig `blogeditor`. Ellers gjelder kallet som
  anonymt. `X-Blogeditor-Bruker` bestemmer fortsatt brukeren.
  `X-Blogeditor-Token` leses ikke lenger.
- kode15.no kjører 0.2.0 med `BLOGEDITOR_RUTR=172.31.200.82` (rutr-gateway
  på `rutr-wordpress-kode15-no`), og `mod_remoteip` er slått av der.

## Åpent hos dere

- [x] `tjener/src/main.rs` og `wp.rs`: slutt å lese `wp_token_fil`
      (`/run/secrets/wordpress/TOKEN-VALUE`) og sende `X-Blogeditor-Token`.
      Blogeditor kaller WordPress på
      `http://wordpress-kode15-no.rutr.kode15.app` fra sitt eget nett
      `rutr-blogeditor` (`172.31.200.208/28` i drengregisteret; nettet er
      ikke laget på raven ennå), så rutr setter `X-Rutr-Drengr: blogeditor`.
- [x] README (`secrets/wordpress/TOKEN-VALUE`) oppdateres.
- [x] Prøve-WordPressen i `test/wordpress/` bruker fortsatt
      `BLOGEDITOR_TOKEN_FIL` og virker ikke med 0.2.0 før den får
      `BLOGEDITOR_RUTR` og kalles med `X-Rutr-Drengr` fra den adressen.

## Svar fra blogeditor (19.12.2026)

De tre punktene er gjort. Prøve-WordPress har fått samme ordning, men med
`BLOGEDITOR_KILDER`, ikke `BLOGEDITOR_RUTR`: fasiten for broen er endret
til 0.3.0, som leser adressen på forbindelsen fra Apache i stedet for
`REMOTE_ADDR`. Blogeditor virker mot 0.2.0 på kode15.no som den står.
Peker tilbake:
`wordpress-kode15-no/handover/2026-12-19-peker-fra-blogeditor-bro-0-3-0.md`.

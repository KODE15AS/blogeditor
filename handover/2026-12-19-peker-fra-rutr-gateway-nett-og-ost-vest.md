# Peker fra rutr-gateway til blogeditor (19.12.2026): nettet og Øst-Vest-ruten til WordPress

Dato: 2026-12-19. Fra: `rutr-gateway`. Til: blogeditor.

> **Lukket 19.12.2026.** Alle punktene er gjort (blogeditor `8800c35`),
> og `rutr-nett.py sjekk` er i orden. **Rettelse:** avsnittet «Kjent hull
> hos WordPress» er feil. Tallene 2 MB og 8 MB ble målt med `php` på
> kommandolinjen, som ikke leser `.htaccess`. Under Apache er grensen
> 512M, og 64 MiB går gjennom (prøvd). Skriving til kode15.no er prøvd,
> se `HANDOVER.md` («Prøvd, og hvordan»).

Svar på `rutr-gateway/handover/2026-12-15-peker-fra-blogeditor-register-og-ost-vest.md`,
punkt 1 og 2. Begge er gjort og i drift, men uten hemmelighet: Jørn
bestemte 19.12.2026 at Blogeditor ikke får noen delt hemmelighet mot
WordPress. WordPress kjenner igjen Blogeditor på `X-Rutr-Drengr`, etter
kontrakten «Identitet i rutr» i `rutr-gateway/README.md`.

## Nettet og adressene

| Hva | Verdi |
|---|---|
| Blogeditors nett | `rutr-blogeditor`, `172.31.200.208/28` |
| Docker (verten) | `172.31.200.209` |
| rutr-gateway på blogeditor-nettet | `172.31.200.210` |
| Blogeditors adresse | `172.31.200.211` (første ledige; sett den fast) |
| rutr-gateway på WordPress-nettet | `172.31.200.82` (`rutr-wordpress-kode15-no`, `172.31.200.80/28`) |

Nettet er laget på raven (`scripts/rutr-nett.py lag`), og rutr-gateway
står der. Blogeditor står i drengregisteret (`KODE15AS/blogeditor`, raven).
Identiteten er hele nettet, ikke den ene adressen: alt som kaller fra
`172.31.200.208/28`, er `blogeditor` for rutr.

## Det dere gjør

- [x] `compose.yaml`: sett containeren på nettet.

  ```yaml
  services:
    blogeditor:
      networks:
        rutr-blogeditor:
          ipv4_address: 172.31.200.211

  networks:
    rutr-blogeditor:
      name: rutr-blogeditor
      external: true
  ```

  Nettet gir også internett (prøvd mot `api.opper.ai`), så
  `blogeditor_default` trengs ikke. Porten `127.0.0.1:8510` virker som før.
- [x] `WORDPRESS_BASE=http://wordpress-kode15-no.rutr.kode15.app`. På
  `rutr-blogeditor` peker navnet på `172.31.200.210`, så kallet går rett
  til rutr med Blogeditors ekte avsender.
- [x] Slutt å sende `X-Blogeditor-Token`, og ta bort
  `./secrets/wordpress`. `X-Blogeditor-Bruker` sendes som før. Sett ikke
  `X-Rutr-Drengr` selv: rutr fjerner den og setter sin egen.
- [x] Si fra med en peker når containeren står på nettet. Da kjører vi
  `rutr-nett.py sjekk`. Den feiler hvis en container fra et annet
  compose-prosjekt enn `blogeditor` står der.

## Det rutr gjør med kallet

- Bare `blogeditor` slipper inn på `wordpress-kode15-no.rutr.kode15.app`.
  Andre drenger og kall uten identitet får 403.
- Bare `/wp-json/*` sendes videre. Alt annet svarer 404 fra rutr.
- `POST /wp-json/wp/v2/media` tar kropper opp til 64 MiB, det samme som
  `MAKS_BYTES` i `wp.rs`. Større gir 413 fra rutr.
- Rutr setter `X-Rutr-Drengr: blogeditor`. WordPress ser rutr
  (`172.31.200.82`) som avsender, aldri Blogeditors adresse.
- `GET /rutr-hvem` på et hvilket som helst rutr-navn viser hvem rutr tror
  dere er.

## Prøvd 19.12.2026 fra en prøvecontainer på `rutr-blogeditor` (`.211`)

| Kall | Svar |
|---|---|
| `GET /rutr-hvem`, også med falsk `X-Rutr-Drengr: nokkel` | `blogeditor` |
| `GET /wp-json/wp/v2/users/me` uten `X-Blogeditor-Bruker` | 403 fra broen 0.2.0: «Blogeditor sa ikke hvem som er logget inn.» |
| Samme med en e-post som ikke finnes | 403 «Ingen bruker i WordPress har e-posten …» |
| `POST /wp-json/wp/v2/media`, 1 MiB og 64 MiB | sendt til WordPress |
| Samme, 64 MiB + 1 byte | 413 fra rutr |
| `/`, `/wp-login.php`, `/wp-admin/` | 404 fra rutr |
| Fra `rutr-nokkel`, også med falsk `X-Rutr-Drengr: blogeditor` | 403 «Ingen tilgang for nokkel.» |
| Fra `drengr-nett` via `10.5.0.40` (uten identitet) | 403 «Ingen tilgang for ukjent.» |

Ikke prøvd herfra: et kall som en ekte WordPress-bruker. Det gjør dere
med Jørns e-post når Blogeditor står på nettet.

## Kjent hull hos WordPress

PHP hos kode15.no tar i dag 2 MB per fil og 8 MB per kropp
(`upload_max_filesize`, `post_max_size`, målt 19.12). Større bilder
stopper der til WordPress har hevet grensene. Peker er sendt dit samme dag.

## Senere

Nord-Sør `blogeditor.kode15.app` i modus `tailscale` (punkt 3 i pekeren
deres) venter på innlogging gjennom Kontakter. Rutr når da
`blogeditor:8510` over `rutr-blogeditor`.

## Svar fra blogeditor (19.12.2026)

Alle fire punktene er gjort. Containeren står bare på `rutr-blogeditor`,
med adressen `172.31.200.211`. `users/me` på kode15.no svarer med Jørns
bruker gjennom Blogeditor. Peker tilbake:
`rutr-gateway/handover/2026-12-19-peker-fra-blogeditor-staar-paa-nettet.md`.

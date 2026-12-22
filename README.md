# blogeditor

Editor for blogginnleggene på `kode15.no`, med agenter som hjelper
skribenten. Samtalen står til venstre og editoren til høyre, i én visning
der teksten skrives og blokkene og bildene ordnes. Innlegget lagres som WordPress-blokker og
publiseres på drengen `wordpress-kode15-no`.

Blogeditor er en hugr (norm «hugr»): en drengr med Zoo Code og Opper, bygget
fra `ravnkodr`. Agentene rører aldri programmet. De hjelper bare brukeren
med innholdet, og de publiserer aldri.

## Lenker

| Hva | Tilgang | URL |
|---|---|---|
| Blogeditor | 🌐 Offentlig (krever innlogging i Kontakter og rollen «Blogeditor») | https://blogeditor.kode15.app |
| Healthcheck | 🔒 Kun lokalt på raven | http://127.0.0.1:8510/healthz |
| Nettsiden innleggene publiseres på | 🌐 Offentlig | https://kode15.no |
| Sandkassen: Blogeditor mot prøve-WordPress, for å prøve uten at noe havner på kode15.no | 🔒 Kun Tailscale (bare Jørns bruker) | https://cadify104raven.tail14de1b.ts.net:8449/ |
| Prøve-Blogeditor lokalt (samme som sandkassen, for prøvene) | 🔒 Kun lokalt på raven | http://127.0.0.1:8512/ |
| Prøve-WordPress | 🔒 Kun Tailscale | https://cadify104raven.tail14de1b.ts.net:8448/ |
| wp-admin i prøve-WordPress | 🔒 Kun Tailscale (krever innlogging) | https://cadify104raven.tail14de1b.ts.net:8448/wp-admin/ |
| Dette repoet på GitHub | 🌐 Offentlig (krever innlogging) | https://github.com/KODE15AS/blogeditor |
| Plattformnormer (fasit) | 🌐 Offentlig (krever innlogging) | https://github.com/KODE15AS/raven-platform |

🌐 Offentlig — kan nås fra internett. 🔒 Kun Tailscale — kun internt.

Brukeren i prøve-WordPress er `prove`, med passordet i
`secrets/prove-wordpress-admin/ADMIN-PASS` på raven.

## Status

Chat 0 (15.12.2026): editoren er bygget og prøvd mot prøve-WordPress.
19.12.2026: Blogeditor er koblet til `kode15.no` over Øst-Vest, uten
hemmelighet mot WordPress.

| Del | Tilstand |
|---|---|
| Editoren: tekst, flytting av blokker, angre, bilder, galleri, bildeverktøy (roter, speilvend, beskjær) | Virker |
| Fremhevet bilde, kategori og utdrag | Virker |
| Lagre utkast, publiser, oppdater, papirkurv | Virker, mot prøve-WordPress |
| Stil per innlegg | Virker, ikke sammenlignet med temaet på `kode15.no` |
| Agentenes verktøy | Virker når de kalles direkte |
| Agentene | Nøkkelen til Opper er levert 19.12, og en samtale med en agent er prøvd av Jørn |
| `kode15.no` | Koblet til. Lesing, utkast, endring, opplasting av bilde og papirkurv er prøvd 19.12 (prøvene er slettet). Ingenting er publisert der ennå |
| Innlogging gjennom Kontakter | Virker, prøvd i drift 22.12: innlogging, utlogging og stille innlogging etter omstart |

Hva som gjenstår, og i hvilken rekkefølge, står i
[`handover/HANDOVER.md`](handover/HANDOVER.md) («Det som gjenstår»).

## Slik brukes den

Skriv tittelen og så teksten. `/` på en tom linje setter inn overskrift,
bilde, galleri eller sitat. Marker tekst for fet, kursiv og lenke. «Bilde»
i stripen viser blokkene som kort som kan dras. Ctrl+Z angrer, også det en
agent har gjort. «Lagre utkast» lagrer i WordPress, og «Publiser» spør
først. Hele bruksanvisningen står i `handover/HANDOVER.md` («Slik brukes
editoren»).

## Drift (raven)

```sh
cd ~/dev/blogeditor
docker compose up -d --build
curl -fsS http://127.0.0.1:8510/healthz
docker logs -f blogeditor
```

Oppsettet står i `.env` (se `.env.example`). Den eneste hemmeligheten er
nøkkelen til Opper, en fil i `secrets/opper/TOKEN-VALUE` levert av
Bitvordr.

WordPress nås over Øst-Vest på `http://wordpress-kode15-no.rutr.kode15.app`,
uten hemmelighet: containeren står på nettet `rutr-blogeditor`, og
rutr-gateway forteller WordPress at kallet kommer fra Blogeditor
(`X-Rutr-Drengr`).

Prøveoppsettet (prøve-WordPress, en liksom-rutr og en egen
prøve-Blogeditor) startes og fjernes med `test/wordpress/start.sh` og
`test/wordpress/start.sh fjern`. `test/wordpress/prov-bro.sh` prøver
veien fra Blogeditor til WordPress.

## Dokumentene

| Fil | Hva |
|---|---|
| [`handover/HANDOVER.md`](handover/HANDOVER.md) | Spesifikasjonen, hva som er levert og prøvd, og hva som gjenstår |
| [`AGENTS.md`](AGENTS.md) | For den som utvikler Blogeditor: oppbygningen, grensen for agentene og prøvene |
| [`docs/erfaringsoverforing.md`](docs/erfaringsoverforing.md) | Alt som er lagt rundt Zoo Code, og hvordan hver tilpasning prøves |
| [`docs/2026-12-15-konsept-dual-mode-editor.md`](docs/2026-12-15-konsept-dual-mode-editor.md) | Konseptet fra Jørn |
| [`wordpress/blogeditor-bro.php`](wordpress/blogeditor-bro.php) | Mu-pluginen WordPress trenger, med Apache-oppsettet [`blogeditor-bro.conf`](wordpress/blogeditor-bro.conf) |

## Slik jobber vi

Følg RAVEN-normene i `KODE15AS/raven-platform` (README «RAVEN-normer»).

# blogeditor

Editor for blogginnleggene på `kode15.no`, med agenter som hjelper
skribenten. Samtalen står til venstre og editoren til høyre, med Tekstmodus
og Bildemodus på samme innlegg. Innlegget lagres som WordPress-blokker og
publiseres på drengen `wordpress-kode15-no`.

Blogeditor er en hugr (norm «hugr»): en drengr med Zoo Code og Opper, bygget
fra `ravnkodr`. Agentene rører aldri programmet. De hjelper bare brukeren
med innholdet, og de publiserer aldri.

## Lenker

| Hva | Tilgang | URL |
|---|---|---|
| Blogeditor | 🔒 Kun Tailscale (bare Jørns bruker) | https://cadify104raven.tail14de1b.ts.net:8447/ |
| Healthcheck | 🔒 Kun lokalt på raven | http://127.0.0.1:8510/healthz |
| Prøve-WordPress (det Blogeditor er koblet til i dag) | 🔒 Kun Tailscale | https://cadify104raven.tail14de1b.ts.net:8448/ |
| wp-admin i prøve-WordPress | 🔒 Kun Tailscale (krever innlogging) | https://cadify104raven.tail14de1b.ts.net:8448/wp-admin/ |
| Nettsiden innleggene skal publiseres på | 🌐 Offentlig | https://kode15.no |
| Dette repoet på GitHub | 🌐 Offentlig (krever innlogging) | https://github.com/KODE15AS/blogeditor |
| Plattformnormer (fasit) | 🌐 Offentlig (krever innlogging) | https://github.com/KODE15AS/raven-platform |

🌐 Offentlig — kan nås fra internett. 🔒 Kun Tailscale — kun internt.

Brukeren i prøve-WordPress er `prove`, med passordet i
`secrets/prove-wordpress-admin/ADMIN-PASS` på raven.

## Status

Chat 0 (15.12.2026): editoren er bygget og prøvd mot prøve-WordPress.

| Del | Tilstand |
|---|---|
| Editoren: Tekstmodus, Bildemodus, angre, bilder, galleri, beskjæring | Virker |
| Fremhevet bilde, kategori og utdrag | Virker |
| Lagre utkast, publiser, oppdater, papirkurv | Virker, mot prøve-WordPress |
| Stil per innlegg | Virker, ikke sammenlignet med temaet på `kode15.no` |
| Agentenes verktøy | Virker når de kalles direkte |
| Agentene | **Svarer ikke:** nøkkelen til Opper er ikke levert |
| `kode15.no` | **Ikke koblet til.** Ingenting er skrevet dit |
| Innlogging gjennom Kontakter | Ikke påbegynt. Adgangen er Tailscale-brukeren |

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

Oppsettet står i `.env` (se `.env.example`). Hemmelighetene er filer i
`secrets/`, levert av Bitvordr: `opper/TOKEN-VALUE` og
`wordpress/TOKEN-VALUE`.

Prøve-WordPress startes og fjernes med `test/wordpress/start.sh` og
`test/wordpress/start.sh fjern`.

## Dokumentene

| Fil | Hva |
|---|---|
| [`handover/HANDOVER.md`](handover/HANDOVER.md) | Spesifikasjonen, hva som er levert og prøvd, og hva som gjenstår |
| [`AGENTS.md`](AGENTS.md) | For den som utvikler Blogeditor: oppbygningen, grensen for agentene og prøvene |
| [`docs/erfaringsoverforing.md`](docs/erfaringsoverforing.md) | Alt som er lagt rundt Zoo Code, og hvordan hver tilpasning prøves |
| [`docs/2026-12-15-konsept-dual-mode-editor.md`](docs/2026-12-15-konsept-dual-mode-editor.md) | Konseptet fra Jørn |
| [`wordpress/blogeditor-bro.php`](wordpress/blogeditor-bro.php) | Mu-pluginen WordPress trenger |

## Slik jobber vi

Følg RAVEN-normene i `KODE15AS/raven-platform` (README «RAVEN-normer»).

# __NAVN__

__BESKRIVELSE__

## Lenker

| Hva | Tilgang | URL |
|---|---|---|
| GitHub-repo | 🔒 | https://github.com/__ORG__/__NAVN__ |
| Web-UI | 🔒 | Vises i Ravnkodr, til høyre for samtalen. Ikke eksponert ellers: containeren svarer på port 8000 på sitt eget Docker-nett. |

## Hva dette er

En Drengr: ett repo, én container (`__NAVN__`). Prosjektet er opprettet
i Ravnkodr __DATO__. Det ligger på raven i `~/dev/__NAVN__`.

## Kjøre og sjekke

```sh
docker compose up -d --build   # bygg og start containeren
bash sjekk.sh                  # sjekken: bygger og kjører prøvene
```

## Lokale filer og backup

`data/` og `.env` ligger utenfor Git. Samtalene fra Ravnkodr ligger hos
Ravnkodr, ikke her. Prosjektet har ingen backup av `data/` ennå.

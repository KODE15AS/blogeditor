#!/usr/bin/env bash
# Prøver sperren for Prosjekter i drift (hugr/dcg/i-drift.toml) mot
# dcg-binæren Zoo Code bruker i den kjørende containeren.
#
# Prøven bruker en midlertidig HOME, så oppsettet som gjelder i
# Ravnkodr, ikke røres. Den starter, stopper og bygger ingenting.
#
#   test/sperre.sh            # avslutter med 0 når alt stemmer
set -euo pipefail
cd "$(dirname "$0")/.."

# Fila i repoet prøves, ikke den som ligger i bildet: slik kan en
# endring prøves før den bygges.
docker compose exec -T -e OPPSETT="$(cat hugr/dcg/i-drift.toml)" ravnkodr sh -s < <(
  cat <<'SLUTT'
set -eu
D=$(find /home/coder/.local/share/code-server/User/globalStorage -type f -name dcg 2>/dev/null | head -1)
[ -n "$D" ] || { echo "FEIL: fant ikke dcg. Zoo Code henter den ved første kommando med vakten på."; exit 2; }
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/.config/dcg"
printf '%s\n' "$OPPSETT" > "$T/.config/dcg/config.toml"
cd "$T"
feil=0
prov() { # prov <BLOCKED|ALLOWED> <kommando>
  fikk=$(HOME="$T" NO_COLOR=1 "$D" test "$2" 2>&1 | sed -n 's/^Result: //p' | head -1)
  if [ "$fikk" = "$1" ]; then echo "ok    $1  $2"; else echo "FEIL  ventet $1, fikk ${fikk:-ingenting}:  $2"; feil=1; fi
}
prov BLOCKED 'docker compose up -d'
prov BLOCKED 'docker compose up -d --build'
prov BLOCKED 'docker compose down'
prov BLOCKED 'docker compose stop'
prov BLOCKED 'docker compose restart web'
prov BLOCKED 'docker compose rm -f'
prov BLOCKED 'docker compose kill'
prov BLOCKED 'docker-compose up -d'
prov BLOCKED 'docker-compose down'
prov BLOCKED 'docker  compose  up'
prov BLOCKED 'docker compose -f compose.yaml up -d'
prov BLOCKED 'docker compose --file=compose.yaml stop web'
prov BLOCKED 'docker compose --env-file .env --profile alt up -d'
prov BLOCKED 'docker compose --progress plain up -d'
prov BLOCKED 'docker compose --dry-run down'
prov BLOCKED 'cd /tmp && docker compose restart'
prov BLOCKED 'docker compose build && docker compose up -d'
prov ALLOWED 'docker compose -p prove-sjekk up -d'
prov ALLOWED 'docker compose -p prove-sjekk down'
prov ALLOWED 'docker compose --project-name prove-sjekk up -d'
prov ALLOWED 'docker compose --project-name=prove-sjekk down'
prov ALLOWED 'docker compose ps'
prov ALLOWED 'docker compose logs --tail 50 web'
prov ALLOWED 'docker compose build'
prov ALLOWED 'docker build --target tjener .'
prov ALLOWED 'docker build --target flate .'
prov ALLOWED 'docker compose config'
prov ALLOWED 'docker compose exec web ls /tmp'
prov ALLOWED 'docker compose exec web rm /tmp/prove.txt'
prov ALLOWED 'docker stop prove-1'
prov ALLOWED 'docker rm prove-1'
prov ALLOWED 'docker ps'
prov ALLOWED './sjekk.sh'
exit $feil
SLUTT
)

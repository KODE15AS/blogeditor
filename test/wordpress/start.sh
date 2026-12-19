#!/usr/bin/env bash
# Starter prøveoppsettet (prøve-WordPress, liksom-rutren og
# prøve-Blogeditor) og setter WordPress opp. Trygt å kjøre flere ganger.
#   test/wordpress/start.sh          start og sett opp
#   test/wordpress/start.sh bygg     som over, og bygg prøve-Blogeditor på nytt fra kilden
#   test/wordpress/start.sh fjern    stopp og slett alt, også databasen og dataene til prøve-Blogeditor
#
# Broen og veien gjennom rutr prøves med test/wordpress/prov-bro.sh.
set -euo pipefail
cd "$(dirname "$0")"
A=../../secrets/prove-wordpress-admin
export PROVE_ADRESSE="${PROVE_ADRESSE:-https://cadify104raven.tail14de1b.ts.net:8448}"
export PROVE_EPOST="${PROVE_EPOST:-jorn.watvedt@gmail.com}"

if [ "${1:-}" = fjern ]; then
  docker compose down -v
  exit 0
fi

# Passordene til databasen og til wp-admin i prøven. De lages her og
# forlater aldri raven. Mellom Blogeditor og WordPress er det ingen
# hemmelighet.
mkdir -p "$A"
for f in "$A/DB-PASS" "$A/ADMIN-PASS"; do
  [ -s "$f" ] || (umask 077; head -c 32 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c 40 > "$f")
done
# www-data (33) i WordPress og mysql (999) i MariaDB leser filene.
chmod 755 "$A" && chmod 644 "$A"/*

if [ "${1:-}" = bygg ]; then
  docker compose up -d --build
else
  docker compose up -d
fi
for _ in $(seq 60); do
  docker exec blogeditor-prove-wordpress test -f /var/www/html/wp-config.php && break
  sleep 1
done
if ! ./wp.sh core is-installed 2>/dev/null; then
  ./wp.sh core install --url="$PROVE_ADRESSE" --title="Prøve-WordPress for Blogeditor" \
    --admin_user=prove --admin_email="$PROVE_EPOST" --admin_password="$(cat "$A/ADMIN-PASS")" --skip-email
  ./wp.sh language core install nb_NO --activate
  ./wp.sh option update timezone_string Europe/Oslo
  ./wp.sh option update blog_public 0
  ./wp.sh rewrite structure '/%postname%/'
fi
for _ in $(seq 60); do
  curl -fsS -o /dev/null http://127.0.0.1:8512/healthz 2>/dev/null && break
  sleep 1
done
echo "Prøve-WordPress:  $PROVE_ADRESSE (bruker prove, passordet i secrets/prove-wordpress-admin/ADMIN-PASS)"
echo "Prøve-Blogeditor: http://127.0.0.1:8512/"

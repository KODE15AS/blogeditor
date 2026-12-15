#!/usr/bin/env bash
# Starter prøve-WordPress og setter den opp. Trygt å kjøre flere ganger.
#   test/wordpress/start.sh          start og sett opp
#   test/wordpress/start.sh fjern    stopp og slett alt, også databasen
set -euo pipefail
cd "$(dirname "$0")"
S=../../secrets/prove-wordpress
A=../../secrets/prove-wordpress-admin
export PROVE_ADRESSE="${PROVE_ADRESSE:-https://cadify104raven.tail14de1b.ts.net:8448}"
EPOST="${PROVE_EPOST:-jorn.watvedt@gmail.com}"

if [ "${1:-}" = fjern ]; then
  docker compose down -v
  exit 0
fi

# Hemmeligheten Blogeditor og prøve-WordPress deler, ligger for seg:
# mappen monteres også i Blogeditor. Passordene ligger i $A.
mkdir -p "$S" "$A"
for f in "$S/TOKEN-VALUE" "$A/DB-PASS" "$A/ADMIN-PASS"; do
  [ -s "$f" ] || (umask 077; head -c 32 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c 40 > "$f")
done
# www-data (33) i WordPress og mysql (999) i MariaDB leser filene.
chmod 755 "$S" "$A" && chmod 644 "$S"/* "$A"/*

docker compose up -d
wp() {
  docker run --rm --user 33:33 --volumes-from blogeditor-prove-wordpress \
    --network container:blogeditor-prove-wordpress \
    -e WORDPRESS_DB_HOST=db -e WORDPRESS_DB_NAME=wordpress -e WORDPRESS_DB_USER=wordpress \
    -e WORDPRESS_DB_PASSWORD="$(cat "$A/DB-PASS")" -e BLOGEDITOR_TOKEN_FIL=/run/secrets/prove/TOKEN-VALUE \
    -e HTTP_X_FORWARDED_PROTO=https \
    wordpress:cli-php8.3 wp "$@"
}
for _ in $(seq 60); do
  docker exec blogeditor-prove-wordpress test -f /var/www/html/wp-config.php && break
  sleep 1
done
if ! wp core is-installed 2>/dev/null; then
  wp core install --url="$PROVE_ADRESSE" --title="Prøve-WordPress for Blogeditor" \
    --admin_user=prove --admin_email="$EPOST" --admin_password="$(cat "$A/ADMIN-PASS")" --skip-email
  wp language core install nb_NO --activate
  wp option update timezone_string Europe/Oslo
  wp option update blog_public 0
  wp rewrite structure '/%postname%/'
fi
echo "Prøve-WordPress: $PROVE_ADRESSE (bruker prove, passordet i secrets/prove-wordpress-admin/ADMIN-PASS)"

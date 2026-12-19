#!/usr/bin/env bash
# wp-cli mot prøve-WordPress: test/wordpress/wp.sh post list
set -euo pipefail
cd "$(dirname "$0")"
exec docker run --rm --user 33:33 --volumes-from blogeditor-prove-wordpress \
  --network container:blogeditor-prove-wordpress \
  -e WORDPRESS_DB_HOST=db -e WORDPRESS_DB_NAME=wordpress -e WORDPRESS_DB_USER=wordpress \
  -e WORDPRESS_DB_PASSWORD="$(cat ../../secrets/prove-wordpress-admin/DB-PASS)" \
  -e HTTP_X_FORWARDED_PROTO=https \
  wordpress:cli-php8.3 wp "$@"

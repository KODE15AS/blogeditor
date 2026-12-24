#!/usr/bin/env bash
# Sjekken til Blogeditor. Grønn før hver commit: avslutter med 0.
#
#   tjeneren   cargo test (og ingen advarsler fra kompilatoren)
#   flaten     svelte-check og vitest
#   broen      php -l på wordpress/blogeditor-bro.php og kode15-webp.php
#   skriptene  bash -n og python3 -m py_compile
#   knappene   node --check på agentknappene i samtalen (hugr/blankt-ui.py)
#   oppsettet  docker compose config for drift og prøve
#
# Feiler et ledd, vises slutten av utskriften fra det, og sjekken er rød.
# Ingenting her når WordPress, Kontakter eller containeren i drift.
set -uo pipefail
cd "$(dirname "$0")"

LOGG=$(mktemp)
trap 'rm -f "$LOGG"' EXIT
rod=0

ledd() {
  local navn=$1; shift
  if "$@" >"$LOGG" 2>&1; then
    echo "ok    $navn"
  else
    echo "RØD   $navn"
    tail -n 40 "$LOGG" | sed 's/^/      /'
    rod=1
  fi
}

uten_advarsler() {
  # En bygget kasse skriver ikke advarslene på nytt.
  (cd tjener && touch src/main.rs && cargo build --tests 2>&1 | tee /dev/stderr | (! grep -q '^warning'))
}

ledd "tjeneren: cargo test" bash -c 'cd tjener && cargo test -q'
ledd "tjeneren: ingen advarsler" uten_advarsler
ledd "flaten: svelte-check" bash -c 'cd flate && npm run -s check'
ledd "flaten: vitest" bash -c 'cd flate && npm test --silent'
ledd "mu-pluginene: php -l" docker run --rm -v "$PWD/wordpress:/w:ro" php:8.3-cli sh -c "php -l /w/blogeditor-bro.php && php -l /w/kode15-webp.php"
ledd "skriptene: bash -n" bash -c 'for f in sjekk.sh test/*.sh test/wordpress/*.sh; do bash -n "$f" || exit 1; done'
ledd "skriptene: python" bash -c 'for f in hugr/*.py test/wordpress/*.py; do python3 -m py_compile "$f" || exit 1; done; find hugr test -name __pycache__ -exec rm -rf {} +'
# Agentknappene legges i bygget til Zoo Code. En syntaksfeil der gir en
# tom samtale, og viser seg ellers først i nettleseren.
ledd "agentknappene: node --check" bash -c 'f=$(mktemp --suffix=.mjs) && python3 -c "import importlib.util,pathlib,sys; s=importlib.util.spec_from_file_location(\"b\",\"hugr/blankt-ui.py\"); b=importlib.util.module_from_spec(s); s.loader.exec_module(b); sys.stdout.write(b.AGENT_JS_FORAN+b.agentknapper(pathlib.Path(\"hugr/agenter.json\")))" > "$f" && node --check "$f"; r=$?; rm -f "$f"; exit $r'
ledd "oppsettet: compose" bash -c 'docker compose config -q && PROVE_ADRESSE=x PROVE_EPOST=x docker compose -f test/wordpress/compose.yaml config -q'

if [ "$rod" = 0 ]; then
  echo "Sjekken er grønn."
else
  echo "Sjekken er rød."
fi
exit "$rod"

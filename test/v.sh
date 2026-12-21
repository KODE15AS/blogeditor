#!/usr/bin/env bash
# Hjelper for prøvene: styrer testvinduet (test/vindu.mjs).
#   test/v.sh <navn> js '<uttrykk>'   kjører JavaScript i siden, skriver svaret
#   test/v.sh <navn> bilde            skjermbilde til /tmp/blogeditor-vindu/<navn>.png
#   test/v.sh <navn> klikk 'x y'      et museklikk
#   test/v.sh <navn> tekst '…'        skriver tekst der markøren står
#   test/v.sh <navn> tast Control+z   trykker en tast
set -euo pipefail
M=/tmp/blogeditor-vindu; n=$1; hva=$2
case "$hva" in
  js) rm -f "$M/$n.ut"; printf '%s' "$3" > "$M/$n.js.tmp"; mv "$M/$n.js.tmp" "$M/$n.js"
      for _ in $(seq 300); do [ -f "$M/$n.ut" ] && { cat "$M/$n.ut"; echo; exit 0; }; sleep 0.2; done
      echo "ingen svar fra vinduet" >&2; exit 1 ;;
  bilde) rm -f "$M/$n.png"; touch "$M/$n.bilde"
      for _ in $(seq 50); do [ -f "$M/$n.png" ] && exit 0; sleep 0.2; done
      echo "ikke noe bilde" >&2; exit 1 ;;
  klikk|dra|tekst|tast|fil|gaa|last) printf '%s' "${3:-x}" > "$M/$n.$hva.tmp"; mv "$M/$n.$hva.tmp" "$M/$n.$hva"
      for _ in $(seq 100); do [ -f "$M/$n.$hva" ] || { sleep 0.15; exit 0; }; sleep 0.1; done
      echo "vinduet tok ikke imot" >&2; exit 1 ;;
  *) echo "ukjent: $hva" >&2; exit 2 ;;
esac

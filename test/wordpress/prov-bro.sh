#!/usr/bin/env bash
# Prøver veien fra Blogeditor til WordPress uten hemmelighet, mot
# prøveoppsettet (test/wordpress/start.sh):
#
#   1. Broen (wordpress/blogeditor-bro.php): et kall gjelder som
#      Blogeditor bare når det kommer gjennom rutr fra nettet til
#      Blogeditor. Alle andre veier inn er stengt.
#   2. Hele veien: prøve-Blogeditor lager et utkast, laster opp et bilde
#      og legger utkastet i papirkurven. Det prøven lager, sletter den.
#
#   test/wordpress/prov-bro.sh        0 = alt holdt
#
# Ingenting her når kode15.no.
set -uo pipefail
cd "$(dirname "$0")"
EPOST="${PROVE_EPOST:-jorn.watvedt@gmail.com}"
RUTR=http://wordpress-prove.rutr.kode15.app
RETT=http://127.0.0.1:8511
EDITOR=http://127.0.0.1:8512
MEG=/wp-json/wp/v2/users/me?context=edit
# Adressen WordPress ser rutr på. Den som prøver å lure broen, vet den.
KILDE=172.31.250.18
feil=0

# curl fra en ny container på et av nettene: «blogeditor» er nettet til
# Blogeditor, «wordpress» er nettet til WordPress.
fra() {
  local nett=$1; shift
  docker run --rm --network "prove-rutr-$nett" --entrypoint curl blogeditor:latest -s -m 20 "$@"
}
kode() { "$@" -o /dev/null -w '%{http_code}'; }
felt() { python3 -c 'import sys,json
try: print(json.load(sys.stdin).get(sys.argv[1],""))
except Exception: print("")' "$1"; }
prov() {
  local venter=$1 fikk=$2; shift 2
  if [ "$fikk" = "$venter" ]; then echo "ok    $fikk  $*"; else echo "FEIL  $fikk (ventet $venter)  $*"; feil=1; fi
}
B=(-H "X-Blogeditor-Bruker: $EPOST")
D=(-H 'X-Rutr-Drengr: blogeditor')

echo "Gjennom rutr, fra nettet til Blogeditor:"
prov 200 "$(kode fra blogeditor "${B[@]}" "$RUTR$MEG")" "med e-posten til en bruker: kallet gjelder som brukeren"
prov "$EPOST" "$(fra blogeditor "${B[@]}" "$RUTR$MEG" | felt email)" "WordPress svarer med den samme brukeren"
prov 200 "$(kode fra blogeditor "${B[@]}" -H 'X-Rutr-Drengr: noen-andre' "$RUTR$MEG")" "X-Rutr-Drengr fra den som kaller, erstattes av rutr"
NY="blogeditor-prove-$$@example.com"
NAVN=(-H "X-Blogeditor-Navn: $(printf 'Prøve Person' | base64)")
prov "Prøve Person" "$(fra blogeditor -H "X-Blogeditor-Bruker: $NY" "${NAVN[@]}" "$RUTR$MEG" | felt name)" "en ny person blir bruker, med navnet fra Kontakter"
prov "Nytt Navn" "$(fra blogeditor -H "X-Blogeditor-Bruker: $NY" -H "X-Blogeditor-Navn: $(printf 'Nytt Navn' | base64)" "$RUTR$MEG" | felt name)" "et nytt navn i Kontakter blir nytt visningsnavn"
prov editor "$(./wp.sh user get "$NY" --field=roles 2>/dev/null)" "den nye brukeren er redaktør"
./wp.sh user delete "$NY" --yes >/dev/null 2>&1 || { echo "FEIL  fikk ikke slettet prøvebrukeren $NY"; feil=1; }
SAMTIDIG="blogeditor-samtidig-$$@example.com"
for _ in 1 2 3 4 5 6; do fra blogeditor -H "X-Blogeditor-Bruker: $SAMTIDIG" "${NAVN[@]}" -o /dev/null "$RUTR$MEG" & done; wait
prov 1 "$(./wp.sh user list --search="$SAMTIDIG" --search-columns=user_email --format=count 2>/dev/null)" "seks kall samtidig fra en ny person gir én bruker"
for u in $(./wp.sh user list --search="$SAMTIDIG" --search-columns=user_email --field=ID 2>/dev/null); do ./wp.sh user delete "$u" --yes >/dev/null 2>&1; done
prov 401 "$(kode fra blogeditor "$RUTR$MEG")" "uten X-Blogeditor-Bruker: et vanlig kall uten innlogging"
prov 404 "$(kode fra blogeditor "${B[@]}" "$RUTR/wp-admin/")" "utenfor /wp-json/ slipper ikke gjennom rutr"

echo "Gjennom rutr, fra et annet nett:"
prov 403 "$(kode fra wordpress "${B[@]}" "${D[@]}" -H 'Host: wordpress-prove.rutr.kode15.app' "http://$KILDE$MEG")" "rutr kjenner ikke nettet, og slipper ikke kallet gjennom"

echo "Rett til WordPress, utenom rutr (skal aldri gjelde som Blogeditor):"
prov 403 "$(kode curl -s -m 20 "${B[@]}" "${D[@]}" "$RETT$MEG")" "fra verten, med begge overskriftene"
prov 403 "$(kode curl -s -m 20 "${B[@]}" "${D[@]}" -H "X-Forwarded-For: $KILDE" "$RETT$MEG")" "fra verten, med X-Forwarded-For satt til adressen til rutr"
prov 403 "$(kode curl -s -m 20 "${B[@]}" "${D[@]}" -H "Blogeditor-Avsender: $KILDE" -H "BLOGEDITOR_AVSENDER: $KILDE" "$RETT$MEG")" "fra verten, med en overskrift som heter det samme som variabelen fra Apache"
prov 403 "$(kode fra wordpress "${B[@]}" "${D[@]}" -H "X-Forwarded-For: $KILDE" "http://wordpress$MEG")" "fra en annen container på nettet til WordPress"
prov 200 "$(kode curl -s -m 20 "$RETT/wp-json/wp/v2/posts")" "uten overskriftene: den åpne lesingen virker som før"

echo "Hele veien, gjennom prøve-Blogeditor:"
T=(-H "Tailscale-User-Login: $EPOST")
prov "$EPOST" "$(curl -s -m 20 "${T[@]}" "$EDITOR/api/wp/users/me?context=edit" | felt email)" "Blogeditor kaller WordPress som den som er logget inn"
innlegg=$(curl -s -m 20 "${T[@]}" -H 'content-type: application/json' -d '{"title":"Prøve av broen","status":"draft","content":"<!-- wp:paragraph -->\n<p>Slettes av prøven.</p>\n<!-- /wp:paragraph -->"}' "$EDITOR/api/wp/posts")
innlegg_id=$(echo "$innlegg" | felt id)
prov draft "$(echo "$innlegg" | felt status)" "et utkast er laget (innlegg ${innlegg_id:-?})"
prov "tailscale:$EPOST" "$(./wp.sh post meta get "$innlegg_id" _blogeditor_person 2>/dev/null)" "broen skrev den faste id-en til den som lagret"
png=$(mktemp --suffix=.png)
base64 -d > "$png" <<< 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=='
bilde=$(curl -s -m 60 "${T[@]}" -H 'content-type: image/png' -H 'content-disposition: attachment; filename="prove-av-broen.png"' --data-binary "@$png" "$EDITOR/api/wp/media")
rm -f "$png"
bilde_id=$(echo "$bilde" | felt id)
prov image/png "$(echo "$bilde" | felt mime_type)" "et bilde er lastet opp (media ${bilde_id:-?})"
if [ -n "$innlegg_id" ]; then
  prov trash "$(curl -s -m 20 "${T[@]}" -X DELETE "$EDITOR/api/wp/posts/$innlegg_id" | felt status)" "utkastet ligger i papirkurven"
fi
prov 403 "$(kode curl -s -m 20 "${T[@]}" "$EDITOR/api/wp/users")" "det editoren ikke trenger, sendes ikke videre"
# Rydder: det prøven laget, slettes for godt.
if [ -n "$innlegg_id$bilde_id" ]; then
  # shellcheck disable=SC2086
  if ./wp.sh post delete $innlegg_id $bilde_id --force >/dev/null 2>&1; then echo "ok    ryddet: innlegget og bildet er slettet"; else echo "FEIL  fikk ikke ryddet (innlegg ${innlegg_id:-?}, media ${bilde_id:-?})"; feil=1; fi
fi

[ "$feil" = 0 ] && echo "Alt holdt." || echo "Noe holdt ikke."
exit "$feil"

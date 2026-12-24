#!/usr/bin/env bash
# Prøver veien for e-post til Autoblog, mot prøveoppsettet
# (test/wordpress/start.sh). Brevene kommer fra liksom-epost
# (liksom-epost.py), ikke fra en postboks: den svarer som leveransen hos
# drengen `epost`. Den ekte veien, fra STW gjennom epost og rutr-gateway,
# prøves ikke her.
#
#   1. Vekkingen (POST /epost/ny-post): gjelder bare når den kommer
#      gjennom rutr fra nettet til epost. Alle andre veier er stengt.
#   2. Leveransen: bare Blogeditor når brevene, og bare gjennom rutr.
#   3. Et brev legges inn, står i tilstanden, leses, vedleggene hentes,
#      og brevet legges bort. Det prøven lager, rydder den bort.
#
#   test/wordpress/prov-epost.sh        0 = alt holdt
#   test/wordpress/prov-epost.sh brev   legger et brev med to bilder og et
#                                       notat i sandkassen, og lar det ligge.
#                                       «Start Autoblog» prøves i vinduet.
#   test/wordpress/prov-epost.sh tom    tar bort brevene som ligger der
#
# Å starte Autoblog krever et vindu med samtalen, og prøves ikke her.
# Ingenting her når kode15.no eller autoblog@kode15.no.
set -uo pipefail
cd "$(dirname "$0")"
EPOST="${PROVE_EPOST:-jorn.watvedt@gmail.com}"
EDITOR=http://127.0.0.1:8512
STYR=http://127.0.0.1:8513
T=(-H "Tailscale-User-Login: $EPOST")
J=(-H 'content-type: application/json')
feil=0

fra() {
  local nett=$1; shift
  docker run --rm --network "prove-rutr-$nett" --entrypoint curl blogeditor:latest -s -m 20 "$@"
}
kode() { "$@" -o /dev/null -w '%{http_code}'; }
prov() {
  local venter=$1 fikk=$2; shift 2
  if [ "$fikk" = "$venter" ]; then echo "ok    $fikk  $*"; else echo "FEIL  $fikk (ventet $venter)  $*"; feil=1; fi
}
# Et uttrykk i Python over JSON-svaret på stdin (`d`).
les() { python3 -c 'import sys,json
try:
    d = json.load(sys.stdin); print(eval(sys.argv[1]))
except Exception as e: print("?", type(e).__name__)' "$1"; }
tilstand() { curl -s -m 20 "${T[@]}" "$EDITOR/api/tilstand"; }
# Venter til uttrykket over tilstanden gir «True», høyst 20 sekunder.
vent() {
  for _ in $(seq 40); do
    [ "$(tilstand | les "$1")" = True ] && return 0
    sleep 0.5
  done
  return 1
}

# Et brev som JSON: et notat i Markdown og to bilder (PNG, laget her).
brev() {
  python3 - "$1" "$2" <<'PY'
import base64, json, struct, sys, zlib

def png(bredde, hoyde, farge):
    rad = lambda y: b"\0" + b"".join(bytes(min(255, int(c * (0.55 + 0.45 * x / bredde) * (0.7 + 0.3 * y / hoyde))) for c in farge) for x in range(bredde))
    del_ = lambda slag, data: struct.pack(">I", len(data)) + slag + data + struct.pack(">I", zlib.crc32(slag + data))
    raa = b"".join(rad(y) for y in range(hoyde))
    return b"\x89PNG\r\n\x1a\n" + del_(b"IHDR", struct.pack(">IIBBBBB", bredde, hoyde, 8, 2, 0, 0, 0)) + del_(b"IDAT", zlib.compress(raa, 6)) + del_(b"IEND", b"")

b64 = lambda data: base64.b64encode(data).decode()
notat = """# Notater fra julelunsjen

- 18. desember 2026, i kantina på KODE15 i Rakkestad
- 23 av leietakerne var med
- Marit på kjøkkenet serverte ribbe og riskrem
- Neste fellesarrangement: nyttårsfrokost 8. januar 2027
"""
print(json.dumps({
    "fra": sys.argv[1],
    "emne": sys.argv[2],
    "dato": "2026-12-24T11:03:00+00:00",
    "tekst": "Hei Autoblog,\n\nLag et innlegg om julelunsjen vi hadde på huset 18. desember. Notatene mine ligger ved, og to bilder fra lunsjen.\n\nHold det kort og hyggelig.\n\nJørn",
    "vedlegg": [
        {"navn": "Notater julelunsj.md", "mime": "text/markdown", "base64": b64(notat.encode())},
        {"navn": "Kantina.png", "mime": "image/png", "base64": b64(png(960, 600, (196, 164, 120)))},
        {"navn": "Langbordet.png", "mime": "image/png", "base64": b64(png(960, 600, (92, 122, 138)))},
    ],
}))
PY
}

if [ "${1:-}" = tom ]; then
  curl -s -m 20 -X DELETE "$STYR/prove/brev" >/dev/null
  # Blogeditor leser innboksen på nytt når den vekkes.
  fra epost -X POST -o /dev/null http://blogeditor-prove.rutr.kode15.app/epost/ny-post
  vent 'len(d["epost"]) == 0' && echo "Ingen brev venter i sandkassen." || { echo "Brevene står fortsatt i tilstanden."; exit 1; }
  exit 0
fi

if [ "${1:-}" = brev ]; then
  svar=$(brev 'Jørn Watvedt <jorn@kode15.no>' 'Julelunsj på huset' | curl -s -m 30 "${J[@]}" -d @- "$STYR/prove/brev")
  uid=$(echo "$svar" | les 'd["uid"]')
  if vent "any(b['uid'] == $uid for b in d['epost'])"; then
    echo "Brev $uid venter på Autoblog i sandkassen. Det ligger til det startes, legges bort eller tas bort med «prov-epost.sh tom»."
    exit 0
  fi
  echo "Brevet kom ikke fram til prøve-Blogeditor (svar fra liksom-epost: $svar)."
  exit 1
fi

VEKK=/epost/ny-post
echo "Vekkingen, gjennom rutr:"
prov 202 "$(kode fra epost -X POST http://blogeditor-prove.rutr.kode15.app$VEKK)" "fra nettet til epost: Blogeditor tar imot"
prov 202 "$(kode fra epost -X POST -H 'X-Rutr-Drengr: noen-andre' http://blogeditor-prove.rutr.kode15.app$VEKK)" "X-Rutr-Drengr fra den som kaller, erstattes av rutr"
prov 404 "$(kode fra epost http://blogeditor-prove.rutr.kode15.app/api/tilstand)" "epost når ikke noe annet i Blogeditor"
prov 404 "$(kode fra epost -X POST "${J[@]}" -d '{"tekst":"x"}' http://blogeditor-prove.rutr.kode15.app/api/oppdrag)" "epost kan ikke gi agentene et oppdrag"
prov 403 "$(kode fra blogeditor -X POST -H 'X-Rutr-Drengr: epost' -H 'Host: blogeditor-prove.rutr.kode15.app' http://172.31.250.2$VEKK)" "fra et annet nett, med overskriften satt selv: rutr slipper det ikke gjennom"

echo "Vekkingen, utenom rutr (skal aldri gjelde som epost):"
prov 403 "$(kode curl -s -m 20 -X POST "$EDITOR$VEKK")" "fra verten, uten noe"
prov 403 "$(kode curl -s -m 20 -X POST "${T[@]}" -H 'X-Rutr-Drengr: epost' "$EDITOR$VEKK")" "fra verten, som en innlogget bruker med overskriften satt selv"
prov 403 "$(kode fra blogeditor -X POST -H 'X-Rutr-Drengr: epost' http://blogeditor:8510$VEKK)" "fra en annen container på nettet til Blogeditor"
prov 403 "$(docker exec blogeditor-prove curl -s -m 20 -o /dev/null -w '%{http_code}' -X POST -H 'X-Rutr-Drengr: epost' http://127.0.0.1:8510$VEKK)" "fra en prosess i containeren (der agentene kjører)"
prov 403 "$(kode curl -s -m 20 "${T[@]}" -H 'X-Rutr-Drengr: epost' "$EDITOR$VEKK")" "GET slipper ikke inn"

echo "Leveransen hos epost:"
prov 200 "$(kode fra blogeditor http://epost-prove.rutr.kode15.app/innboks)" "Blogeditor når innboksen gjennom rutr"
prov 403 "$(kode fra wordpress -H 'X-Rutr-Drengr: blogeditor' -H 'Host: epost-prove.rutr.kode15.app' http://172.31.250.18/innboks)" "fra et annet nett slipper ikke rutr kallet gjennom"
prov 403 "$(kode fra epost -H 'X-Rutr-Drengr: blogeditor' -H 'Host: epost-prove.rutr.kode15.app' http://172.31.250.34/innboks)" "epost når ikke leveransen som Blogeditor"
prov 403 "$(docker exec blogeditor-prove curl -s -m 20 -o /dev/null -w '%{http_code}' http://127.0.0.1:8510/api/tilstand)" "en prosess i containeren ser ikke brevene"

echo "Et brev, hele veien:"
for_innboks=$(curl -s -m 20 "${T[@]}" "$EDITOR/api/innboks" | les 'sorted(x["id"] for x in d)')
svar=$(brev 'Prøve Avsender <prove@example.com>' "Prøve av e-post $$" | curl -s -m 30 "${J[@]}" -d @- "$STYR/prove/brev")
uid=$(echo "$svar" | les 'd["uid"]')
prov 202 "$(echo "$svar" | les 'd["vekket"]')" "liksom-epost la inn brev ${uid:-?} og vekket Blogeditor gjennom rutr"
vent "any(b['uid'] == $uid for b in d['epost'])"
prov "Prøve av e-post $$" "$(tilstand | les "[b['emne'] for b in d['epost'] if b['uid'] == $uid][0]")" "brevet står i tilstanden, som stripen leser"
prov 3 "$(tilstand | les "[len(b['vedlegg']) for b in d['epost'] if b['uid'] == $uid][0]")" "med de tre vedleggene"
prov True "$(curl -s -m 20 "${T[@]}" "$EDITOR/api/epost/$uid" | les 'd["tekst"].startswith("Hei Autoblog,")')" "teksten i brevet kan leses"
prov 400 "$(kode curl -s -m 20 "${T[@]}" "$EDITOR/api/epost/999999")" "et brev som ikke venter, kan ikke leses"
forberedt=$(curl -s -m 60 "${T[@]}" -X POST "$EDITOR/api/epost/$uid/forbered")
prov "['bilde', 'bilde', 'tekst']" "$(echo "$forberedt" | les 'sorted(x["slag"] for x in d["filer"])')" "vedleggene ligger i innboksen til samtalen"
prov "[]" "$(echo "$forberedt" | les 'd["avvist"]')" "ingen vedlegg ble avvist"
prov True "$(curl -s -m 60 "${T[@]}" -X POST "$EDITOR/api/epost/$uid/forbered" | les "sorted(x['id'] for x in d['filer']) == $(echo "$forberedt" | les 'sorted(x["id"] for x in d["filer"])')")" "et nytt forsøk henter dem ikke en gang til"
bilde=$(echo "$forberedt" | les '[x["id"] + "/" + x["fil"] for x in d["filer"] if x["slag"] == "bilde"][0]')
prov image/png "$(curl -s -m 20 "${T[@]}" -o /dev/null -w '%{content_type}' "$EDITOR/api/innboks/$bilde")" "flaten får hentet et bilde fra brevet"
prov 400 "$(kode curl -s -m 20 "${T[@]}" -X DELETE "${J[@]}" -d '{"bekreftet":false}' "$EDITOR/api/epost/$uid")" "uten bekreftelse legges ikke brevet bort"
prov 403 "$(kode curl -s -m 20 "${T[@]}" -X POST "${J[@]}" -d '{"bilder":0}' -H 'Origin: https://eksempel.no' "$EDITOR/api/epost/$uid/start")" "en fremmed side kan ikke starte Autoblog"
prov "$uid" "$(curl -s -m 20 "${T[@]}" -X DELETE "${J[@]}" -d '{"bekreftet":true}' "$EDITOR/api/epost/$uid" | les 'd["lagt_bort"]')" "brevet er lagt bort"
prov False "$(tilstand | les "any(b['uid'] == $uid for b in d['epost'])")" "det står ikke lenger i tilstanden"
prov True "$(curl -s -m 20 "$STYR/prove/levert" | les "$uid in d")" "og epost har flyttet det til «Levert»"
prov "lagt bort" "$(docker exec blogeditor-prove tail -n 1 /data/epost-logg.jsonl | les 'd["hva"] if d["uid"] == '"$uid"' else "en annen linje"')" "loggen sier hvem som la det bort"

# Rydder: vedleggene prøven la i innboksen, og linjen i loggen.
ryddet=ja
for id in $(curl -s -m 20 "${T[@]}" "$EDITOR/api/innboks" | les "' '.join(x['id'] for x in d if x['id'] not in $for_innboks)"); do
  curl -s -m 20 "${T[@]}" -X DELETE "${J[@]}" -d '{"bekreftet":true}' -o /dev/null "$EDITOR/api/innboks/$id" || ryddet=nei
done
docker exec blogeditor-prove sed -i "/\"uid\":$uid,/d" /data/epost-logg.jsonl || ryddet=nei
prov "$for_innboks" "$(curl -s -m 20 "${T[@]}" "$EDITOR/api/innboks" | les 'sorted(x["id"] for x in d)')" "ryddet: innboksen til samtalen er som før"
[ "$ryddet" = ja ] || { echo "FEIL  fikk ikke ryddet"; feil=1; }

[ "$feil" = 0 ] && echo "Alt holdt." || echo "Noe holdt ikke."
exit "$feil"

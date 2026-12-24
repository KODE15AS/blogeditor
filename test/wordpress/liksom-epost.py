#!/usr/bin/env python3
"""Liksom-epost for prøvene: gjør det leveransen hos drengen `epost` gjør
for Blogeditor (epost/README.md, «Leveranse»), uten noen postboks.

Port 8105, leveransen. Nås bare gjennom liksom-rutren, og bare med
X-Rutr-Drengr: blogeditor, slik epost gir Blogeditor autoblog@kode15.no:

    GET  /innboks                  brevene som venter, uten teksten
    GET  /melding/{uid}            brevet med teksten
    GET  /vedlegg/{uid}/{seksjon}  et vedlegg
    POST /kvitter/{uid}            brevet flyttes til «Levert»

Port 8106, bare for prøvene (127.0.0.1:8513 på verten). Den ekte epost
har ikke noe slikt: der kommer brevene fra STW.

    POST   /prove/brev    legger et brev i innboksen, og vekker Blogeditor
    GET    /prove/levert  uid-ene som er kvittert
    DELETE /prove/brev    tømmer alt

Brevene ligger i minnet, og er borte etter en omstart.
"""
import base64
import json
import os
import threading
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

# Vekkingen går gjennom liksom-rutren, som setter X-Rutr-Drengr: epost.
VEKK = os.environ.get("VEKK", "")

laas = threading.Lock()
innboks = {}  # uid -> brev
levert = []
neste_uid = [1]


def kort(b):
    return {"uid": b["uid"], "fra": b["fra"], "emne": b["emne"], "dato": b["dato"], "vedlegg": [{k: v[k] for k in ("seksjon", "navn", "mime")} for v in b["vedlegg"]]}


class Svarer(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def svar(self, kode, kropp, slag="application/json"):
        data = kropp if isinstance(kropp, bytes) else (kropp if isinstance(kropp, str) else json.dumps(kropp, ensure_ascii=False)).encode()
        self.send_response(kode)
        self.send_header("Content-Type", slag)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def kropp(self):
        return self.rfile.read(int(self.headers.get("Content-Length") or 0))


class Leveranse(Svarer):
    def slipper_inn(self):
        if self.path == "/healthz":
            self.svar(200, "ok", "text/plain")
            return False
        if self.headers.get("X-Rutr-Drengr") != "blogeditor":
            self.svar(401, "Ingen postboks for den som kaller.", "text/plain")
            return False
        return True

    def do_GET(self):
        if not self.slipper_inn():
            return
        ledd = self.path.strip("/").split("/")
        with laas:
            if ledd == ["innboks"]:
                return self.svar(200, [kort(b) for _, b in sorted(innboks.items())])
            b = innboks.get(int(ledd[1])) if len(ledd) >= 2 and ledd[1].isdigit() else None
            if b and ledd[0] == "melding" and len(ledd) == 2:
                return self.svar(200, {**kort(b), "til": "autoblog@kode15.no", "tekst": b["tekst"], "kuttet": False})
            if b and ledd[0] == "vedlegg" and len(ledd) == 3:
                for v in b["vedlegg"]:
                    if v["seksjon"] == ledd[2]:
                        return self.svar(200, v["data"], v["mime"])
        self.svar(404, "Finnes ikke.", "text/plain")

    def do_POST(self):
        self.kropp()
        if not self.slipper_inn():
            return
        ledd = self.path.strip("/").split("/")
        if len(ledd) == 2 and ledd[0] == "kvitter" and ledd[1].isdigit():
            with laas:
                if innboks.pop(int(ledd[1]), None):
                    levert.append(int(ledd[1]))
                    return self.svar(200, {"kvittert": int(ledd[1])})
        self.svar(404, "Finnes ikke.", "text/plain")


class Prove(Svarer):
    def do_GET(self):
        if self.path == "/prove/levert":
            with laas:
                return self.svar(200, list(levert))
        self.svar(404, "Finnes ikke.", "text/plain")

    def do_DELETE(self):
        if self.path == "/prove/brev":
            with laas:
                innboks.clear()
                levert.clear()
            return self.svar(200, {"tomt": True})
        self.svar(404, "Finnes ikke.", "text/plain")

    def do_POST(self):
        inn = json.loads(self.kropp() or b"{}")
        if self.path != "/prove/brev":
            return self.svar(404, "Finnes ikke.", "text/plain")
        with laas:
            uid = neste_uid[0]
            neste_uid[0] += 1
            innboks[uid] = {
                "uid": uid,
                "fra": inn.get("fra", "Prøve <prove@example.com>"),
                "emne": inn.get("emne", "(uten emne)"),
                "dato": inn.get("dato"),
                "tekst": inn.get("tekst", ""),
                "vedlegg": [{"seksjon": str(i + 2), "navn": v["navn"], "mime": v.get("mime", "application/octet-stream"), "data": base64.b64decode(v["base64"])} for i, v in enumerate(inn.get("vedlegg", []))],
            }
        vekket = None
        if VEKK and inn.get("vekk", True):
            try:
                # Som epost: bare tekniske tall, aldri avsender eller emne.
                foresporsel = urllib.request.Request(VEKK, data=json.dumps({"ny_post": 1}).encode(), headers={"Content-Type": "application/json"}, method="POST")
                vekket = urllib.request.urlopen(foresporsel, timeout=10).status
            except urllib.error.HTTPError as e:
                vekket = e.code
            except Exception as e:  # noqa: BLE001
                vekket = str(e)
        self.svar(200, {"uid": uid, "vekket": vekket})


if __name__ == "__main__":
    threading.Thread(target=ThreadingHTTPServer(("0.0.0.0", 8106), Prove).serve_forever, daemon=True).start()
    ThreadingHTTPServer(("0.0.0.0", 8105), Leveranse).serve_forever()

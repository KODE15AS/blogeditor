#!/usr/bin/env python3
"""Lytter på kallene Zoo Code sender til Opper, for prøvene.

    docker exec -d <container> python3 <repo>/test/lytt.py <port> <loggmappe>

Sender alt uendret videre til Opper og skriver hvert kall til
<loggmappe>/<nr>.json: stien, modellen, verktøyskjemaene og statusen
Opper svarte med. Nøkkelen skrives aldri. Bare til prøving: i drift
peker Zoo Code rett på Opper.

Står det et tall i <loggmappe>/feil, svarer lytteren selv 500 på så
mange kall som har et verktøysvar etter modellens siste melding. Slik prøves det at Zoo
Code sender en gyldig samtale når den prøver på nytt.
"""

from __future__ import annotations

import http.client
import json
import sys
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

OPPER = "api.opper.ai"
HOPP = {"host", "content-length", "transfer-encoding", "connection", "keep-alive", "accept-encoding"}
teller = 0
laas = threading.Lock()


class Lytter(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    mappe: Path

    def log_message(self, *_):  # stille
        pass

    def _skal_feile(self) -> bool:
        fil = self.mappe / "feil"
        with laas:
            try:
                igjen = int(fil.read_text().strip())
            except (OSError, ValueError):
                return False
            if igjen <= 0:
                return False
            fil.write_text(str(igjen - 1))
            return True

    def _videre(self):
        global teller
        lengde = int(self.headers.get("Content-Length") or 0)
        kropp = self.rfile.read(lengde) if lengde else b""
        with laas:
            teller += 1
            nr = teller
        post = {"metode": self.command, "sti": self.path}
        try:
            d = json.loads(kropp) if kropp else {}
            post.update(
                modell=d.get("model"),
                tenkenivaa=d.get("reasoning_effort"),
                stream=d.get("stream"),
                tool_choice=d.get("tool_choice"),
                parallel_tool_calls=d.get("parallel_tool_calls"),
                roller=[m.get("role") for m in d.get("messages", [])],
                tools=d.get("tools"),
            )
        except ValueError:
            pass
        roller = post.get("roller") or []
        siste = len(roller) - 1 - roller[::-1].index("assistant") if "assistant" in roller else len(roller)
        if "tool" in roller[siste:] and self._skal_feile():
            post["status"] = 500
            post["feil"] = "lytteren svarte 500 (prøve)"
            svar = b'{"error":{"message":"lytteren svarte 500 (prove)","type":"server_error"}}'
            self.send_response(500)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(svar)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(svar)
            (self.mappe / f"{nr:04d}.json").write_text(json.dumps(post, ensure_ascii=False, indent=1), encoding="utf-8")
            self.close_connection = True
            return
        hoder = {k: v for k, v in self.headers.items() if k.lower() not in HOPP}
        forb = http.client.HTTPSConnection(OPPER, timeout=600)
        forb.request(self.command, self.path, body=kropp or None, headers=hoder)
        svar = forb.getresponse()
        post["status"] = svar.status
        self.send_response(svar.status)
        for k, v in svar.getheaders():
            if k.lower() not in HOPP:
                self.send_header(k, v)
        self.send_header("Connection", "close")
        self.end_headers()
        feiltekst = b""
        try:
            while True:
                bit = svar.read1(65536)
                if not bit:
                    break
                if svar.status >= 400 and len(feiltekst) < 4000:
                    feiltekst += bit
                self.wfile.write(bit)
                self.wfile.flush()
        except (BrokenPipeError, ConnectionResetError):
            pass
        finally:
            forb.close()
        if feiltekst:
            post["feil"] = feiltekst.decode("utf-8", "replace")
        (self.mappe / f"{nr:04d}.json").write_text(json.dumps(post, ensure_ascii=False, indent=1), encoding="utf-8")
        self.close_connection = True

    do_GET = do_POST = _videre


def hoved(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    Lytter.mappe = Path(argv[2])
    Lytter.mappe.mkdir(parents=True, exist_ok=True)
    # Kjøres inne i containeren til Ravnkodr, og lytter bare der:
    # lytteren sender nøkkelen videre og skal ikke nås utenfra.
    ThreadingHTTPServer(("127.0.0.1", int(argv[1])), Lytter).serve_forever()
    return 0


if __name__ == "__main__":
    sys.exit(hoved(sys.argv))

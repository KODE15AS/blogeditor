# Blogeditor: én container med code-server og Zoo Code (Hugren), og
# tjeneren som eier flaten, innleggene og veien til WordPress. Imaget har
# verken Docker-klient, Git-nøkler eller nettleser: agentene hjelper bare
# med innholdet, gjennom MCP-tjeneren i tjeneren.
#
# Versjonene er pinnet. Det blanke UI-et (hugr/blankt-ui.py) treffer
# eksakte tekster i Zoo Code og code-server, og bygget feiler når en av
# dem ikke treffer. Oppgrader derfor én ting om gangen.

# --- Flaten (Svelte) -------------------------------------------------------
FROM node:22-trixie-slim AS flate
WORKDIR /app
COPY flate/package.json flate/package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY flate/ .
RUN npm run build

# --- Tjeneren (Rust) -------------------------------------------------------
# Samme Debian-utgave som imaget den kjører i (glibc).
FROM rust:1-slim-trixie AS tjener
WORKDIR /app
COPY tjener/Cargo.toml tjener/Cargo.lock ./
COPY tjener/src src
RUN cargo build --release --locked

# --- Utvidelsen som holder det blanke UI-et ---------------------------------
# code-server stoler på extensions.json og ser ikke en mappe som bare er
# kopiert inn (Cadifai, testfunn 16). Utvidelsen pakkes derfor som vsix.
FROM node:22-trixie-slim AS utvidelse
WORKDIR /utv
COPY hugr/oppstart-extension/ .
RUN npx --yes @vscode/vsce@3 package --skip-license --allow-missing-repository -o /oppstart.vsix

# --- Hugren: code-server med Zoo Code og blankt UI --------------------------
FROM codercom/code-server:4.140.0-debian AS hugr

ARG ZOO_VERSJON=3.98.3
ARG ZOO_SHA256=62493b216ca5a80cac7443d4b0854a9b585f945983d232b2a6172c067823e4cb

USER root
# poppler-utils og pandoc: tekstutgaven av PDF-er og Word-dokumenter
# brukeren laster opp (tjener/src/innboks.rs). Poppler er valgt som i
# Cadifai: PyMuPDF er AGPL.
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates curl python3 poppler-utils pandoc \
  && rm -rf /var/lib/apt/lists/* \
  && install -d -o coder -g coder /data /opt/blogeditor

# workbench.html eies av root. Det blanke UI-et skrives inn i den under.
RUN chown coder /usr/lib/code-server/lib/vscode/out/vs/code/browser/workbench/workbench.html

USER coder
COPY --from=utvidelse --chown=coder /oppstart.vsix /tmp/oppstart.vsix
RUN curl -fsSL -o /tmp/zoo.vsix \
      "https://open-vsx.org/api/ZooCodeOrganization/zoo-code/${ZOO_VERSJON}/file/ZooCodeOrganization.zoo-code-${ZOO_VERSJON}.vsix" \
  && echo "${ZOO_SHA256}  /tmp/zoo.vsix" | sha256sum -c - \
  && code-server --install-extension /tmp/zoo.vsix \
  && code-server --install-extension /tmp/oppstart.vsix \
  && rm /tmp/zoo.vsix /tmp/oppstart.vsix

# Knappene over skrivefeltet lages av agentene i fasiten.
COPY --chown=coder hugr/blankt-ui.py hugr/agenter.json /opt/blogeditor/
RUN python3 /opt/blogeditor/blankt-ui.py \
      "$(ls -d /home/coder/.local/share/code-server/extensions/zoocodeorganization.zoo-code-${ZOO_VERSJON}*)" \
      /usr/lib/code-server/lib/vscode/out/vs/code/browser/workbench/workbench.html \
      /home/coder/.local/share/blogeditor-zoo.json \
      /opt/blogeditor/agenter.json

# Det Blogeditor trenger av Zoo Code, må finnes i denne utgaven. Bygget
# feiler med navnet på det som mangler (docs/erfaringsoverforing.md).
COPY --chown=coder hugr/zoo-krav.py /opt/blogeditor/zoo-krav.py
RUN python3 /opt/blogeditor/zoo-krav.py \
      "$(ls -d /home/coder/.local/share/code-server/extensions/zoocodeorganization.zoo-code-${ZOO_VERSJON}*)"

# --- Blogeditor ---------------------------------------------------------------
FROM hugr
COPY --chown=coder hugr/ /opt/blogeditor/hugr/
COPY --from=tjener /app/target/release/blogeditor /usr/local/bin/blogeditor
COPY --from=flate /app/dist /opt/blogeditor/flate

ENV BLOGEDITOR_FLATE=/opt/blogeditor/flate \
    BLOGEDITOR_HUGR=/opt/blogeditor/hugr
# Tjeneren starter som root, leser nøkkelen til Opper i /hemmelig (bare
# root kan åpne mappen) og går over til coder før noe annet skjer. Da
# når ikke en terminal i code-server nøkkelen (tjener/src/main.rs).
USER root
RUN install -d -m 700 -o root -g root /hemmelig
ENV BLOGEDITOR_OPPER_FIL=/hemmelig/opper/TOKEN-VALUE
EXPOSE 8510
ENTRYPOINT ["dumb-init", "--"]
CMD ["blogeditor"]

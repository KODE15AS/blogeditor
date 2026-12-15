# Ravnkodr: én container med code-server og Zoo Code (Hugren), og
# tjeneren som eier stripen, Prosjektene, GitHub og Docker.
#
# Versjonene er pinnet. Det blanke UI-et (hugr/blankt-ui.py) treffer
# eksakte tekster i Zoo Code og code-server, og bygget feiler når en av
# dem ikke treffer. Oppgrader derfor én ting om gangen.

# --- Stripen (Svelte) ------------------------------------------------------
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

# --- Nettleseren til agentene (Playwright) ----------------------------------
# Bare pakken som styrer nettleseren. Selve Chromium hentes under, i
# imaget den kjører i.
FROM node:22-trixie-slim AS nettleser
WORKDIR /n
COPY hugr/nettleser/package.json hugr/nettleser/package-lock.json ./
RUN npm ci --no-audit --no-fund --omit=dev

# --- Hugren: code-server med Zoo Code og blankt UI --------------------------
FROM codercom/code-server:4.140.0-debian AS hugr

ARG ZOO_VERSJON=3.98.3
ARG ZOO_SHA256=62493b216ca5a80cac7443d4b0854a9b585f945983d232b2a6172c067823e4cb

USER root
# Docker-klienten: Ravnkodr starter og stopper Prosjektenes containere
# gjennom docker.sock på raven. Ingen Docker-tjeneste i imaget.
# xz-utils: Zoo Code henter sikkerhetsvakten (DCG) som .tar.xz første gang
# en agent kjører en kommando. Uten xz feiler alle kommandoer.
# poppler-utils og pandoc: tekstutgaven av PDF-er og Word-dokumenter
# brukeren laster opp (tjener/src/innboks.rs). Poppler er valgt som i
# Cadifai: PyMuPDF er AGPL.
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates curl git jq python3 unzip xz-utils openssh-client \
       poppler-utils pandoc \
  && install -m 0755 -d /etc/apt/keyrings \
  && curl -fsSL https://download.docker.com/linux/debian/gpg -o /etc/apt/keyrings/docker.asc \
  && echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/debian trixie stable" \
     > /etc/apt/sources.list.d/docker.list \
  && apt-get update \
  && apt-get install -y --no-install-recommends docker-ce-cli docker-compose-plugin docker-buildx-plugin \
  && rm -rf /var/lib/apt/lists/*

# Nettleseren til agentene (tjener/src/nettleser.rs): Playwright og den
# hodeløse Chromium som hører til utgaven av Playwright. Den kjøres med
# Node fra code-server. Pakken ligger i /opt/ravnkodr/node_modules, der
# hugr/nettleser/nettleser.mjs finner den.
ENV PLAYWRIGHT_BROWSERS_PATH=/opt/ravnkodr/nettlesere
COPY --from=nettleser /n/node_modules /opt/ravnkodr/node_modules
RUN /usr/lib/code-server/lib/node /opt/ravnkodr/node_modules/playwright-core/cli.js install --with-deps --only-shell chromium \
  && rm -rf /var/lib/apt/lists/* \
  && chmod -R a+rX /opt/ravnkodr/nettlesere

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

COPY --chown=coder hugr/blankt-ui.py /opt/ravnkodr/blankt-ui.py
RUN python3 /opt/ravnkodr/blankt-ui.py \
      "$(ls -d /home/coder/.local/share/code-server/extensions/zoocodeorganization.zoo-code-${ZOO_VERSJON}*)" \
      /usr/lib/code-server/lib/vscode/out/vs/code/browser/workbench/workbench.html \
      /home/coder/.local/share/ravnkodr-zoo.json

# Det Ravnkodr trenger av Zoo Code, må finnes i denne utgaven. Bygget
# feiler med navnet på det som mangler (docs/erfaringsoverforing.md).
COPY --chown=coder hugr/zoo-krav.py /opt/ravnkodr/zoo-krav.py
RUN python3 /opt/ravnkodr/zoo-krav.py \
      "$(ls -d /home/coder/.local/share/code-server/extensions/zoocodeorganization.zoo-code-${ZOO_VERSJON}*)"

# --- Ravnkodr ---------------------------------------------------------------
FROM hugr
COPY --chown=coder hugr/ /opt/ravnkodr/hugr/
# Reglene for Σ-er, planer og overleveringer, som agentene får som regel.
COPY --chown=coder docs/sigma-og-planer.md /opt/ravnkodr/docs/sigma-og-planer.md
COPY --from=tjener /app/target/release/ravnkodr /usr/local/bin/ravnkodr
COPY --from=flate /app/dist /opt/ravnkodr/flate

ENV RAVNKODR_FLATE=/opt/ravnkodr/flate \
    RAVNKODR_HUGR=/opt/ravnkodr/hugr
EXPOSE 8500
ENTRYPOINT ["dumb-init", "--"]
CMD ["ravnkodr"]

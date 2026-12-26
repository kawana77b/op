FROM rust:1.100.1-slim-trixie

# Create the user
ARG USERNAME=vscode
ARG USER_UID=1000
ARG USER_GID=$USER_UID

RUN groupadd --gid $USER_GID $USERNAME \
  && useradd --uid $USER_UID --gid $USER_GID -m $USERNAME

# Install Dependencies
RUN apt-get update && apt-get install -y --no-install-recommends  \
  build-essential \
  ca-certificates \
  curl \
  mingw-w64 \
  musl-dev \
  musl-tools \
  git \
  zip \
  unzip 

# Install just (task runner), just-lsp (language server for the justfile, used by the VS Code extension)
# and cargo-about (CREDITS generator) from the official release binaries
ARG JUST_VERSION=1.60.0
ARG JUST_LSP_VERSION=0.13.1
ARG CARGO_ABOUT_VERSION=0.9.3
RUN set -eux; \
  target="$(uname -m)-unknown-linux-musl"; \
  tmp="$(mktemp -d)"; \
  cd "$tmp"; \
  just="just-${JUST_VERSION}-${target}.tar.gz"; \
  curl -fsSLO "https://github.com/casey/just/releases/download/${JUST_VERSION}/${just}"; \
  curl -fsSLO "https://github.com/casey/just/releases/download/${JUST_VERSION}/SHA256SUMS"; \
  grep " ${just}\$" SHA256SUMS | sha256sum -c -; \
  tar -xzf "$just" -C /usr/local/bin just; \
  just_lsp="just-lsp-${JUST_LSP_VERSION}-${target}.tar.gz"; \
  curl -fsSLO "https://github.com/terror/just-lsp/releases/download/${JUST_LSP_VERSION}/${just_lsp}"; \
  curl -fsSL "https://github.com/terror/just-lsp/releases/download/${JUST_LSP_VERSION}/SHA256SUMS" -o just-lsp.sha256; \
  grep "/${just_lsp}\$" just-lsp.sha256 | sha256sum -c -; \
  tar -xzf "$just_lsp" -C /usr/local/bin --no-same-owner ./just-lsp; \
  about="cargo-about-${CARGO_ABOUT_VERSION}-${target}"; \
  curl -fsSLO "https://github.com/EmbarkStudios/cargo-about/releases/download/${CARGO_ABOUT_VERSION}/${about}.tar.gz"; \
  curl -fsSL "https://github.com/EmbarkStudios/cargo-about/releases/download/${CARGO_ABOUT_VERSION}/${about}.tar.gz.sha256" -o about.sha256; \
  echo "$(cut -d' ' -f1 about.sha256)  ${about}.tar.gz" | sha256sum -c -; \
  tar -xzf "${about}.tar.gz" -C /usr/local/bin --strip-components=1 "${about}/cargo-about"; \
  cd /; \
  rm -rf "$tmp"; \
  just --version; \
  just-lsp --version; \
  cargo-about --version

USER $USERNAME

WORKDIR /workspaces

ENV SHELL=/bin/bash

CMD ["/bin/bash"]
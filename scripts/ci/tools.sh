#!/usr/bin/env bash
# Installs the pinned tools CI needs, each checked by its fingerprint.
# Plain script, so that CI can move to another service unchanged (D-306, point 2).
set -euo pipefail

BIN="${UNITI_TOOLS:-$HOME/.local/bin}"
mkdir -p "$BIN"

# cargo-deny: licences, sources, and advisories at every build (D-304, point 1).
DENY_VERSION=0.22.3
DENY_SHA256=f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c
if ! "$BIN/cargo-deny" --version 2>/dev/null | grep -q " $DENY_VERSION\$"; then
    work="$(mktemp -d)"
    name="cargo-deny-$DENY_VERSION-x86_64-unknown-linux-musl"
    curl -fsSL -o "$work/$name.tar.gz" \
        "https://github.com/EmbarkStudios/cargo-deny/releases/download/$DENY_VERSION/$name.tar.gz"
    echo "$DENY_SHA256  $work/$name.tar.gz" | sha256sum --check --quiet
    tar -xzf "$work/$name.tar.gz" -C "$work"
    install -m 0755 "$work/$name/cargo-deny" "$BIN/cargo-deny"
    rm -rf "$work"
fi
"$BIN/cargo-deny" --version

# Node.js: builds the web shell and runs its tests; no part of the system.
# Its program alone, without npm: the shell's tool, Yarn, is in the repository.
NODE_VERSION=24.24.0
NODE_SHA256=e18f625c59096773a08eabc889e41a9b44a265478ca3ad36441b66f8216dde17
if [ "$("$BIN/node" --version 2>/dev/null)" != "v$NODE_VERSION" ]; then
    work="$(mktemp -d)"
    name="node-v$NODE_VERSION-linux-x64"
    curl -fsSL -o "$work/$name.tar.xz" "https://nodejs.org/dist/v$NODE_VERSION/$name.tar.xz"
    echo "$NODE_SHA256  $work/$name.tar.xz" | sha256sum --check --quiet
    tar -xJf "$work/$name.tar.xz" -C "$work" "$name/bin/node"
    install -m 0755 "$work/$name/bin/node" "$BIN/node"
    rm -rf "$work"
fi
"$BIN/node" --version

# A browser with no window, for the walk through it (B-24); no part of the
# system. Google's build of Chromium for tests, its version locked.
BROWSER_VERSION=159.0.8154.112
BROWSER_SHA256=698e182d4e1144476a76e1453057a7cd8b4a5532270ff8813942df620b02a802
if [ "$(cat "$BIN/chrome-headless-shell/version" 2>/dev/null)" != "$BROWSER_VERSION" ]; then
    work="$(mktemp -d)"
    name=chrome-headless-shell-linux64
    curl -fsSL -o "$work/$name.zip" \
        "https://storage.googleapis.com/chrome-for-testing-public/$BROWSER_VERSION/linux64/$name.zip"
    echo "$BROWSER_SHA256  $work/$name.zip" | sha256sum --check --quiet
    python3 -m zipfile -e "$work/$name.zip" "$work"
    chmod 0755 "$work/$name/chrome-headless-shell"
    echo "$BROWSER_VERSION" > "$work/$name/version"
    rm -rf "$BIN/chrome-headless-shell"
    mv "$work/$name" "$BIN/chrome-headless-shell"
    rm -rf "$work"
fi
echo "chrome-headless-shell $(cat "$BIN/chrome-headless-shell/version")"

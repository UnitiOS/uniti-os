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

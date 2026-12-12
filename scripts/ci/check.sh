#!/usr/bin/env bash
# The checks of every change: formatting, lints, tests, and the libraries.
set -euo pipefail
cd "$(dirname "$0")/../.."

BIN="${UNITI_TOOLS:-$HOME/.local/bin}"

echo "== formatting";   cargo fmt --all --check
echo "== lints";        cargo clippy --workspace --all-targets --locked -- -D warnings
echo "== tests";        cargo test --workspace --locked
echo "== libraries";    "$BIN/cargo-deny" --locked check
echo "== manifests";    python3 -m unittest discover -q -s tools/manifest-check
                       python3 tools/manifest-check/check.py
echo "== shell scripts"
for script in scripts/ci/*.sh deploy/*.sh deploy/uniti-update keys/*.sh; do
    bash -n "$script"
done
echo "== all checks passed"

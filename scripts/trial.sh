#!/usr/bin/env bash
# A trial organisation on this machine (B-13): the birth package, the modules
# of content/demo, those built in, to be installed, and the standard's words. The link it shows is its
# founder's, who makes a passkey with it, in a browser of this machine.
#   scripts/trial.sh           in a new folder, removed when stopped with Ctrl-C
#   scripts/trial.sh <folder>  kept there, and opened again from there
set -euo pipefail
kept="${1:+$(realpath -m -- "$1")}"
cd "$(dirname "$0")/.."

scripts/ci/shell.sh build
cargo build --locked --package uniti --features trial
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 -B tools/corpus/translate.py "$work/corpus" >/dev/null
"${CARGO_TARGET_DIR:-target}/debug/uniti" trial "${kept:-$work/organisation}" \
    components/c14-web-shell/dist components/c7-identity/pages/dist \
    content/uniti-base content/demo content/built-in \
    "$work"/corpus/standard/{party,item,payment}

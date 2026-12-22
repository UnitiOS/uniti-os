#!/usr/bin/env bash
# A trial organisation on this machine (B-13): the birth package, the modules
# of content/demo, and the standard's `uniti/party`. Everything it records is
# in a new folder, removed when it is stopped with Ctrl-C.
#   scripts/trial.sh
set -euo pipefail
cd "$(dirname "$0")/.."

scripts/ci/shell.sh build
cargo build --locked --package uniti --features trial
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 -B tools/corpus/translate.py "$work/corpus" >/dev/null
"${CARGO_TARGET_DIR:-target}/debug/uniti" trial "$work/organisation" components/c14-web-shell/dist \
    content/uniti-base content/demo "$work/corpus/standard/party"

#!/usr/bin/env bash
# The walk through the browser (B-24): a trial organisation, founded in a new
# folder, as people meet it — logging in with passkeys made by software,
# recording, reading, inviting. The program and the pages are built here where
# they are not yet; the browser is the one `tools.sh` fetched.
set -euo pipefail
cd "$(dirname "$0")/../.."

BIN="${UNITI_TOOLS:-$HOME/.local/bin}"
browser="$BIN/chrome-headless-shell/chrome-headless-shell"
if ! [ -x "$browser" ]; then
    echo "browser.sh: no browser in $BIN; run scripts/ci/tools.sh once" >&2
    exit 1
fi
[ "${1:-}" = built ] || scripts/ci/shell.sh build
cargo build --locked --package uniti --features trial
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 -B tools/corpus/translate.py "$work/corpus" >/dev/null
"$BIN/node" tools/browser/walk.mjs "$browser" "${CARGO_TARGET_DIR:-target}/debug/uniti" trial \
    "$work/organisation" components/c14-web-shell/dist components/c7-identity/pages/dist \
    content/uniti-base content/demo content/built-in \
    "$work"/corpus/standard/{party,item,payment}

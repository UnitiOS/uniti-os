#!/usr/bin/env bash
# The checks of every change: formatting, lints, tests, and the libraries.
set -euo pipefail
cd "$(dirname "$0")/../.."

BIN="${UNITI_TOOLS:-$HOME/.local/bin}"

echo "== formatting";   cargo fmt --all --check
echo "== lints";        cargo clippy --workspace --all-targets --features uniti/trial --locked -- -D warnings
echo "== module corpus"
# The standard's cases through the translator, and the system's samples,
# for the graph's compiler to be tested on (the C2 build sheet).
UNITI_CORPUS="$(mktemp -d)/corpus"; export UNITI_CORPUS
python3 -B tools/corpus/translate.py "$UNITI_CORPUS"
# Operations on values, done by the reference calculator (C3).
python3 -B tools/corpus/values.py "$UNITI_CORPUS/values.tsv"
# The stories of the base modules' rules, for the gates (C10).
python3 -B tools/base-rules/export.py "$UNITI_CORPUS/stories.json"
# No thread is given the stack another left, which may be larger than it asked
# for: a test that needs more than it says fails here, and not only elsewhere.
export GLIBC_TUNABLES=glibc.pthread.stack_cache_size=0
echo "== tests";        cargo test --workspace --features uniti/trial --locked
echo "== libraries";    "$BIN/cargo-deny" --locked check
echo "== manifests";    python3 -m unittest discover -q -s tools/manifest-check
                       python3 tools/manifest-check/check.py
echo "== guard of paths"; python3 -B -m unittest discover -q -s .claude/hooks
echo "== web shell";    scripts/ci/shell.sh
echo "== browser";      scripts/ci/browser.sh built
echo "== notices";      scripts/ci/notices.sh --pages --features trial >/dev/null
echo "== shell scripts"
for script in scripts/*.sh scripts/ci/*.sh deploy/*.sh deploy/uniti-update keys/*.sh; do
    bash -n "$script"
done
echo "== the updater, broken off at each of its commands"
bash deploy/check-update.sh
echo "== all checks passed"

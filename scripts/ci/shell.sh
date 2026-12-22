#!/usr/bin/env bash
# The web shell (C14): its libraries from the copies in the repository, each
# checked by its fingerprint and none of their scripts run (D-388); the
# checker of types, its tests, and the build, into its folder `dist`.
#   scripts/ci/shell.sh          all of it
#   scripts/ci/shell.sh build    the build alone
set -euo pipefail
cd "$(dirname "$0")/../../components/c14-web-shell"

BIN="${UNITI_TOOLS:-$HOME/.local/bin}"
if ! [ -x "$BIN/node" ]; then
    echo "shell.sh: no Node.js in $BIN; run scripts/ci/tools.sh once" >&2
    exit 1
fi
export PATH="$BIN:$PATH" YARN_ENABLE_TELEMETRY=0
yarn() { node .yarn/releases/yarn-4.19.0.cjs "$@"; }

yarn install --immutable --immutable-cache >/dev/null || { yarn install --immutable --immutable-cache; exit 1; }
if [ "${1:-}" != build ]; then
    yarn check
    yarn test
    # Known faults of any library, those that build the shell too (D-304).
    yarn npm audit --all --recursive --environment all
fi
yarn build

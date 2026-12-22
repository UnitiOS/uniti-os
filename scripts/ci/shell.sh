#!/usr/bin/env bash
# The web shell (C14), and the login page of identity (C7), made with the
# shell's tools and none of its libraries: its libraries from the copies in the repository, each
# checked by its fingerprint and none of their scripts run (D-388) — the
# program of esbuild here, for Yarn keeps no fingerprint of a package made for
# one platform; the
# checker of types, its tests, and the build, into the folder `dist` of each.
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

# A new version of esbuild changes this line, from the file its review compared
# with the published one.
echo "ce11cae1409c668e4ed6179aae12646f7a39213b88eaa4246a7dc23984f4f103  .yarn/cache/@esbuild-linux-x64-npm-0.28.2-74b0dea1a6-10c0.zip" \
    | sha256sum --check --quiet
# And no other package without one: those of Yarn's lock file alone.
for zip in .yarn/cache/*.zip; do
    sum="${zip##*-}"; sum="${sum%.zip}"
    case "$zip" in */@esbuild-linux-x64-npm-0.28.2-74b0dea1a6-10c0.zip) continue ;; esac
    grep -q "checksum: 10c0/$sum" yarn.lock || { echo "shell.sh: $zip has no fingerprint in yarn.lock" >&2; exit 1; }
done
yarn install --immutable --immutable-cache >/dev/null || { yarn install --immutable --immutable-cache; exit 1; }
if [ "${1:-}" != build ]; then
    yarn check
    yarn test
    # Known faults of any library, those that build the shell too (D-304).
    yarn npm audit --all --recursive --environment all
fi
yarn build

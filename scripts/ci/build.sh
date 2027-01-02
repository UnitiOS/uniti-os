#!/usr/bin/env bash
# Builds the program and packs a build for the preview.
#   scripts/ci/build.sh <build number> <output folder>
# The package holds the program, and beside it what it serves an organisation
# with: the web shell, identity's pages, and the modules shipped with the
# system, a folder for each place they come from; the notices of the libraries
# built into it; and a file BUILD with its number. The same number is written
# beside the package in build.txt, which installing by pull reads first.
# It needs the submodules, and what scripts/ci/tools.sh installs.
set -euo pipefail
cd "$(dirname "$0")/../.."

build="${1:?the build number}"
out="${2:?the output folder}"
[[ "$build" =~ ^[0-9]+$ ]] || { echo "the build number must be digits: $build" >&2; exit 1; }

stage="$(mktemp -d)"; corpus="$(mktemp -d)"
trap 'rm -rf "$stage" "$corpus"' EXIT

scripts/ci/shell.sh build
UNITI_BUILD="$build" cargo build --release --locked --package uniti
install -m 0755 "${CARGO_TARGET_DIR:-target}/release/uniti" "$stage/uniti"
mkdir "$stage/shell" "$stage/login" "$stage/modules"
cp components/c14-web-shell/dist/{index.html,main.js,shell.css,icon.svg} "$stage/shell/"
cp components/c7-identity/pages/dist/{login,confirm,modules,passkeys,allow}.{html,js} \
    components/c7-identity/pages/dist/login.css "$stage/login/"

# The base modules, the built-in ones, and the words of the standard they use,
# each from its own writing. The demonstration is no part of a release.
python3 -B tools/corpus/translate.py "$corpus/all" >/dev/null
for from in content/uniti-base content/built-in "$corpus"/all/standard/{party,item,payment}; do
    # Not on every branch yet.
    [[ "$from" != content/built-in || -d "$from" ]] || continue
    mkdir "$stage/modules/$(basename "$from")"
    cp "$from"/*.json "$stage/modules/$(basename "$from")/"
done

echo "$build" > "$stage/BUILD"
scripts/ci/notices.sh --pages > "$stage/NOTICES"

mkdir -p "$out"
find "$stage" -type f ! -path "$stage/uniti" -exec chmod 0644 {} +
# Sorted, owned by no one, dated at zero: the same files give the same package.
(cd "$stage" && tar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@0 \
    --mode='u=rwX,go=rX' -cf - -- *) | gzip -n > "$out/uniti-preview.tar.gz"
echo "$build" > "$out/build.txt"
sha256sum "$out/uniti-preview.tar.gz"

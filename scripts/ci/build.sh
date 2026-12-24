#!/usr/bin/env bash
# Builds the program and packs a build for the preview.
#   scripts/ci/build.sh <build number> <output folder>
# The package holds the program, the notices of the libraries built into it,
# and a file BUILD with its number; the same
# number is written beside it in build.txt, which installing by pull reads first.
set -euo pipefail
cd "$(dirname "$0")/../.."

build="${1:?the build number}"
out="${2:?the output folder}"
[[ "$build" =~ ^[0-9]+$ ]] || { echo "the build number must be digits: $build" >&2; exit 1; }

UNITI_BUILD="$build" cargo build --release --locked --package uniti

stage="$(mktemp -d)"
install -m 0755 "${CARGO_TARGET_DIR:-target}/release/uniti" "$stage/uniti"
echo "$build" > "$stage/BUILD"
# With --pages, once the package holds the shell.
scripts/ci/notices.sh > "$stage/NOTICES"

mkdir -p "$out"
# Sorted, owned by no one, dated at zero: the same files give the same package.
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@0 \
    -C "$stage" -cf - BUILD NOTICES uniti | gzip -n > "$out/uniti-preview.tar.gz"
echo "$build" > "$out/build.txt"
rm -rf "$stage"
sha256sum "$out/uniti-preview.tar.gz"

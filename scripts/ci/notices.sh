#!/usr/bin/env bash
# The notices of every library built into the program, as their licences ask
# (LIBRARIES.md, "Notices"): gathered from the sources in vendor/. A library
# with no notice of its own stops the build, to be looked at.
#   scripts/ci/notices.sh [features] > NOTICES
set -euo pipefail
cd "$(dirname "$0")/../.."

echo "Uniti OS is licensed under the Apache License 2.0. It has these libraries"
echo "built in, each under its own licence:"
libraries="$(cargo tree "$@" --package uniti --locked --edges normal --prefix none --no-dedupe |
    { grep -v '(/' || true; } | awk '{print $1 "-" substr($2, 2)}' | LC_ALL=C sort -u)"
[[ -n "$libraries" ]] || echo "(none)"
for library in $libraries; do
    mapfile -t notices < <(find "vendor/$library" -maxdepth 1 -type f -printf '%f\n' |
        grep -iE '^(licen[cs]e|copying|copyright|notice|unlicense)' | LC_ALL=C sort)
    [[ ${#notices[@]} -gt 0 ]] || { echo "no notice in vendor/$library" >&2; exit 1; }
    for notice in "${notices[@]}"; do
        printf '\n\n======== %s: %s\n\n' "$library" "$notice"
        cat "vendor/$library/$notice"
    done
done

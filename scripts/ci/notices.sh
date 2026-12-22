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
# Those whose package holds no text of its licence, each looked at (B-17): who
# made it, the licence it names, that licence's text, and where its source is.
without() {
    local said text
    said="$(sed -n 's/^license = "\(.*\)"$/\1/p' "vendor/$1/Cargo.toml")"
    case "${1%%-[0-9]*} $said" in
        "crypto-glue MPL-2.0" | "webauthn-attestation-ca MPL-2.0" | "webauthn-rs MPL-2.0" | \
            "webauthn-rs-core MPL-2.0" | "webauthn-rs-proto MPL-2.0") text=scripts/ci/licences/MPL-2.0 ;;
        "asn1-rs-impl MIT/Apache-2.0" | "kbkdf MIT OR Apache-2.0") text=LICENSE ;;
        *) echo "no notice in vendor/$1" >&2; exit 1 ;;
    esac
    printf '\n\n======== %s: %s\n\n' "$1" "${text##*/}"
    python3 - "vendor/$1/Cargo.toml" <<'PYTHON'
import sys, tomllib
of = tomllib.load(open(sys.argv[1], "rb"))["package"]
print("By", ", ".join(of["authors"]) + ". Its source, unchanged:", of["repository"], "version", of["version"] + ",")
print("and in the folder vendor/ of the source of this program.\n")
PYTHON
    cat "$text"
}
for library in $libraries; do
    mapfile -t notices < <(find "vendor/$library" -maxdepth 1 -type f -printf '%f\n' |
        grep -iE '^(licen[cs]e|copying|copyright|notice|unlicense)' | LC_ALL=C sort)
    if [[ ${#notices[@]} -eq 0 ]]; then
        without "$library"
        continue
    fi
    for notice in "${notices[@]}"; do
        printf '\n\n======== %s: %s\n\n' "$library" "$notice"
        cat "vendor/$library/$notice"
    done
done

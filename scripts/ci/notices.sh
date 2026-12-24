#!/usr/bin/env bash
# The notices of every library built into the program, as their licences ask
# (LIBRARIES.md, "Notices"): gathered from the sources in vendor/. A library
# with no notice of its own stops the build, to be looked at.
#   scripts/ci/notices.sh [--pages] [features] > NOTICES
# --pages: with those built into the shell, for a build that carries the pages.
set -euo pipefail
cd "$(dirname "$0")/../.."
pages=
if [ "${1:-}" = --pages ]; then
    pages=yes
    shift
fi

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
[ -n "$pages" ] || exit 0
# What the shell is built with, and what that needs in its turn, from the
# copies in the repository.
python3 -I - components/c14-web-shell <<'PYTHON'
import glob, json, sys, zipfile
shell = sys.argv[1]
wanted = list(json.load(open(f"{shell}/package.json", encoding="utf-8"))["dependencies"])
seen = {}
while wanted:
    name = wanted.pop()
    if name in seen:
        continue
    copies = glob.glob(f"{shell}/.yarn/cache/{name.replace('/', '-')}-npm-*.zip")
    if len(copies) != 1:
        sys.exit(f"not one copy of {name}: {copies}")
    with zipfile.ZipFile(copies[0]) as z:
        at = f"node_modules/{name}/"
        of = json.loads(z.read(at + "package.json"))
        names = [n[len(at):] for n in z.namelist() if n.startswith(at) and "/" not in n[len(at):]]
        notices = sorted(n for n in names if n.lower().startswith(("licen", "copying", "copyright", "notice")))
        if not notices:
            sys.exit(f"no notice in {copies[0]}")
        seen[name] = [(f"{name}-{of['version']}", n, z.read(at + n).decode()) for n in notices]
    wanted += of.get("dependencies", {})
for _, notices in sorted(seen.items()):
    for library, name, text in notices:
        print(f"\n\n======== {library}: {name}\n\n{text}", end="")
PYTHON

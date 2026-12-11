#!/usr/bin/env bash
# The check of the recipe on a local machine (D-338, D-386): run as root in a
# fresh Debian with nothing installed, it installs Uniti OS by the recipe and
# tries installing by pull — a good build, a newer one, a forged one, an older
# one, and one that does not start.
#
#   sudo deploy/check-recipe.sh <build 1 package> <build 2 package>
#
# The packages are made by scripts/ci/build.sh with the numbers 1 and 2.
# TEST KEYS ONLY: it makes a throwaway root and CI key on the spot, and the
# server it leaves trusts that throwaway root. Never run it on a real server.
set -euo pipefail
cd "$(dirname "$0")/.."
b1="$(realpath "${1:?build 1 package}")"
b2="$(realpath "${2:?build 2 package}")"

keys="$(mktemp -d)"; builds=/srv/uniti-check-builds
rm -rf "$builds"; mkdir -p "$builds"
pass=0; fail=0
expect() { # expect <what> <wanted> <got>
    if [[ "$2" == "$3" ]]; then echo "PASS  $1"; pass=$((pass+1)); else echo "FAIL  $1: wanted '$2', got '$3'"; fail=$((fail+1)); fi
}
health() { curl -fsS --max-time 2 "${1:-http://127.0.0.1:8080}/health" 2>/dev/null || echo "none"; }
publish() { # publish <number> <package> <key-cert>
    cp "$2" "$builds/uniti-preview.tar.gz"
    rm -f "$builds/uniti-preview.tar.gz.sig"
    ssh-keygen -q -Y sign -f "$3" -n uniti-preview-build "$builds/uniti-preview.tar.gz"
    echo "$1" > "$builds/build.txt"
}
repack() { # repack <package> <new number> <program file or ""> -> new package
    local d; d="$(mktemp -d)"; tar -xzf "$1" -C "$d"; echo "$2" > "$d/BUILD"
    if [[ -n "$3" ]]; then cp "$3" "$d/uniti"; chmod 0755 "$d/uniti"; fi
    tar -C "$d" -czf "$d.tar.gz" BUILD uniti; echo "$d.tar.gz"
}

echo "== throwaway test keys"
apt-get update -qq && apt-get install -y -qq openssh-client curl >/dev/null
ssh-keygen -q -t ed25519 -N "" -C "TEST root" -f "$keys/root"
ssh-keygen -q -t ed25519 -N "" -C "TEST ci" -f "$keys/ci"
ssh-keygen -q -s "$keys/root" -I test-ci -n preview-build -V +1d "$keys/ci.pub"
ssh-keygen -q -t ed25519 -N "" -C "TEST forger" -f "$keys/forger"
ssh-keygen -q -t ed25519 -N "" -C "TEST other root" -f "$keys/other"
ssh-keygen -q -s "$keys/other" -I forged -n preview-build -V +1d "$keys/forger.pub"

echo "== 1. the recipe, from nothing, with build 1 waiting"
publish 1 "$b1" "$keys/ci-cert.pub"
UNITI_BUILDS_URL="file://$builds" UNITI_ROOT_KEY="$keys/root.pub" deploy/install.sh
expect "build 1 installed by the recipe" "ok 1" "$(health)"
expect "reached through Caddy on port 80" "ok 1" "$(health http://127.0.0.1:80)"
expect "the program runs as the user uniti" "uniti" "$(ps -o user= -C uniti | head -1 | tr -d ' ')"
expect "the timer is on" "active" "$(systemctl is-active uniti-update.timer)"

echo "== 2. a newer build"
publish 2 "$b2" "$keys/ci-cert.pub"
systemctl start uniti-update.service || true
expect "build 2 installed by pull" "ok 2" "$(health)"

echo "== 3. a forged build: signed by a key the root never certified"
publish 3 "$(repack "$b2" 3 "")" "$keys/forger-cert.pub"
systemctl start uniti-update.service || true
expect "the forged build refused, build 2 still running" "ok 2" "$(health)"
expect "the refusal remembered" "yes" "$([[ -e /var/lib/uniti/failed/3 ]] && echo yes || echo no)"

echo "== 4. an older build, validly signed"
publish 1 "$b1" "$keys/ci-cert.pub"
systemctl start uniti-update.service || true
expect "the older build ignored" "ok 2" "$(health)"

echo "== 5. a build that does not start"
printf '#!/bin/sh\nexit 1\n' > "$keys/broken"
publish 5 "$(repack "$b2" 5 "$keys/broken")" "$keys/ci-cert.pub"
systemctl start uniti-update.service || true
expect "back to build 2" "ok 2" "$(health)"
expect "the failure remembered" "yes" "$([[ -e /var/lib/uniti/failed/5 ]] && echo yes || echo no)"

echo "== 6. the recipe run again changes nothing"
UNITI_BUILDS_URL="file://$builds" UNITI_ROOT_KEY="$keys/root.pub" deploy/install.sh >/dev/null
expect "still build 2" "ok 2" "$(health)"

echo
echo "passed: $pass, failed: $fail"
journalctl -u uniti-update.service --no-pager -o cat | grep uniti-update: | tail -n 8
rm -rf "$keys"
(( fail == 0 ))

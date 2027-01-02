#!/usr/bin/env bash
# The check of the recipe on a local machine (D-338, D-386): run as root in a
# fresh Debian with nothing installed, it installs Uniti OS by the recipe and
# tries installing by pull — a good build, a newer one, a forged one, an older
# one, and one that does not start.
#
#   sudo deploy/check-recipe.sh <build 1 package> <build 2 package>
#
# The packages are made by scripts/ci/build.sh with the numbers 1 and 2. With an
# organisation too: founded, kept through an update, and put back as it was
# when a build that wrote in it does not start.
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
    (cd "$d" && tar -czf "$d.tar.gz" -- *); echo "$d.tar.gz"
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

echo "== 1b. the organisation this server is for"
install -m 0640 -g uniti deploy/organisation.env.example /etc/uniti/organisation.env
systemctl restart uniti.service
for _ in $(seq 1 30); do [[ "$(health)" == "ok 1" ]] && break; sleep 1; done
expect "founded, and healthy" "ok 1" "$(health)"
links="$(journalctl -u uniti.service --no-pager -o cat | grep -c '/login#invitation=' || true)"
expect "the founder's link, once" "1" "$links"
of=/var/lib/uniti/organisation
expect "its folder is the program's alone" "uniti 700" "$(stat -c '%U %a' $of)"
mark() { cat "$1"/models/* "$1"/kernel/journal/* | sha256sum; } # what is only ever added to

echo "== 2. a newer build"
was="$(mark $of)"
publish 2 "$b2" "$keys/ci-cert.pub"
systemctl start uniti-update.service || true
expect "build 2 installed by pull" "ok 2" "$(health)"
expect "with the same organisation" "$was" "$(mark $of)"
expect "and a copy of it from before" "$was" "$(mark /var/backups/uniti/before-2)"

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

echo "== 6. builds that are not kept, and the organisation"
publish 6 "$(repack "$b2" 6 "")" "$keys/ci-cert.pub"
systemctl start uniti-update.service || true
# The program says it is build 2, and the package 6: so it is not healthy.
expect "back to build 2, the organisation served" "ok 2" "$(health)"
expect "a copy from before it" "yes" "$([[ -d /var/backups/uniti/before-6/kernel ]] && echo yes || echo no)"
printf '#!/bin/sh\necho spoilt > %s/kernel/spoilt\nrm -rf %s/models\nexit 1\n' $of $of > "$keys/spoils"
systemctl stop uniti.service; before="$(mark $of)"; systemctl start uniti.service
publish 7 "$(repack "$b2" 7 "$keys/spoils")" "$keys/ci-cert.pub"
systemctl start uniti-update.service || true
expect "a build that spoils it: back to build 2" "ok 2" "$(health)"
systemctl stop uniti.service
expect "the organisation is as it was" "$before" "$(mark $of)"
systemctl start uniti.service
for _ in $(seq 1 30); do [[ "$(health)" == "ok 2" ]] && break; sleep 1; done
expect "what that build left is set aside" "spoilt" "$(cat /var/backups/uniti/tried-7-*/kernel/spoilt)"
links="$(journalctl -u uniti.service --no-pager -o cat | grep -c '/login#invitation=' || true)"
expect "never founded again" "1" "$links"

echo "== 7. the recipe run again changes nothing"
UNITI_BUILDS_URL="file://$builds" UNITI_ROOT_KEY="$keys/root.pub" deploy/install.sh >/dev/null
expect "still build 2" "ok 2" "$(health)"
expect "both addresses in front of it" "2" "$(grep -c reverse_proxy /etc/caddy/Caddyfile)"
expect "by its number, led to its own address" "https://uniti.example/login" \
    "$(curl -s -o /dev/null -w '%{redirect_url}' http://127.0.0.1:80/login)"

echo
echo "passed: $pass, failed: $fail"
journalctl -u uniti-update.service --no-pager -o cat | grep uniti-update: | tail -n 8
rm -rf "$keys"
(( fail == 0 ))

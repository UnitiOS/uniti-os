#!/usr/bin/env bash
# The updater, broken off at every one of its commands (D-306): it is killed
# there, the machine starts again, a person records something, and it is run to
# its end. Whatever the moment, the build that should run does, and nothing
# recorded is gone. Needs no root and touches nothing outside a folder of its
# own: the server's commands are stood in for.
#
#   deploy/check-update.sh
set -euo pipefail
cd "$(dirname "$0")/.."
all="$(mktemp -d)"; trap 'rm -rf "$all"' EXIT

mkdir "$all/bin"
cat > "$all/bin/systemctl" <<'S'
#!/usr/bin/env bash
# start: what the program does then, as its build is made; stop.
case "$1" in
    stop) rm -f "$AT/running" ;;
    start)
        [[ -e "$AT/running" ]] && exit 0
        # The condition of uniti.service.
        if grep -qs '^back' "$AT/opt/underway"; then exit 0; fi
        [[ -d "$AT/lib/organisation" ]] || exit 1
        if [[ "$(cat "$AT/opt/current/kind")" == spoils ]]; then
            echo spoilt >> "$AT/lib/organisation/facts"; exit 1
        fi
        cp "$AT/opt/current/BUILD" "$AT/running" ;;
esac
S
cat > "$all/bin/curl" <<'S'
#!/usr/bin/env bash
for of; do :; done
case "$of" in
    health) [[ -e "$AT/running" ]] && echo "ok $(cat "$AT/running")" ;;
    *) while [[ "$1" != -o ]]; do [[ $# -gt 1 ]] || exec cat "$of"; shift; done; cp "$of" "$2" ;;
esac
S
printf '#!/bin/sh\nexit 0\n' | tee "$all/bin/sleep" "$all/bin/ssh-keygen" "$all/bin/sync" > /dev/null
chmod +x "$all"/bin/*

for kind in good spoils; do
    mkdir -p "$all/builds-$kind/of"; of="$all/builds-$kind"
    echo 2 | tee "$of/build.txt" > "$of/of/BUILD"; echo "$kind" > "$of/of/kind"
    tar -czf "$of/uniti-preview.tar.gz" -C "$of/of" BUILD kind; touch "$of/uniti-preview.tar.gz.sig"
done

# one <kind> <kill at its n-th command, or 0>: prints nothing if all is well,
# "whole" if it was not broken off, or what is wrong.
one() {
    local kind="$1" n="$2"; export AT="$all/$1-$2" PATH="$all/bin:$PATH"
    mkdir -p "$AT"/{lib/organisation,opt/releases/1,backups}
    echo first > "$AT/lib/organisation/facts"
    echo 1 > "$AT/opt/releases/1/BUILD"; echo good > "$AT/opt/releases/1/kind"
    ln -s releases/1 "$AT/opt/current"
    printf 'BUILDS_URL=%s\nHEALTH_URL=health\n' "$all/builds-$kind" > "$AT/update.env"
    sed -e "s#/etc/uniti/update.env#$AT/update.env#; s#=/opt/uniti#=$AT/opt#; s#=/var/lib/uniti#=$AT/lib#; s#=/var/backups/uniti#=$AT/backups#" \
        "${UPDATER:-deploy/uniti-update}" > "$AT/update"
    systemctl start
    local ended=0
    # In braces, so that the shell's word of the killing is not told.
    { N="$n" bash -c 'set -T; c=0; trap '\''(( ++c != N )) || kill -9 $$'\'' DEBUG; . "$1"' _ "$AT/update" > "$AT/log" 2>&1 || ended=$?; } 2> /dev/null
    local whole=""; (( ended == 137 )) || whole=whole
    # The machine starts again; where the program runs, something is recorded.
    rm -f "$AT/running"; systemctl start || true
    if [[ -e "$AT/running" ]]; then echo later >> "$AT/lib/organisation/facts"; touch "$AT/recorded"; fi
    bash "$AT/update" >> "$AT/log" 2>&1 || true
    bash "$AT/update" >> "$AT/log" 2>&1 || true

    local build=2 wrong=""; [[ "$kind" == good ]] || build=1
    [[ "$(cat "$AT/opt/current/BUILD")" == "$build" ]] || wrong+=" another build in place;"
    [[ "$(cat "$AT/running" 2>/dev/null)" == "$build" ]] || wrong+=" the program does not run;"
    grep -qs first "$AT/lib/organisation/facts" || wrong+=" what was recorded is gone;"
    ! grep -qs spoilt "$AT/lib/organisation/facts" || wrong+=" what the build spoilt is in place;"
    [[ ! -e "$AT/opt/underway" ]] || wrong+=" something is still underway;"
    [[ ! -e "$AT/recorded" ]] || grep -rqs later "$AT/lib/organisation" "$AT"/backups/tried-* ||
        wrong+=" what was recorded after it is gone;"
    [[ -z "$wrong" ]] || { echo "$kind, killed at command $n:$wrong"; sed 's/^/    /' "$AT/log"; }
    [[ -z "$whole" ]] || echo whole
    rm -rf "$AT"
}
export -f one; export all

failed=0
for kind in good spoils; do
    # As many as there are, in groups side by side, until one is not broken off.
    from=1; while :; do
        told="$(seq "$from" $((from + 63)) | xargs -P "$(nproc)" -I{} bash -c 'set -euo pipefail; one "$0" {}' "$kind")"
        if grep -v -e '^whole$' -e '^$' <<< "$told"; then failed=1; fi
        if grep -q '^whole$' <<< "$told"; then break; fi
        from=$((from + 64))
    done
    echo "$kind: broken off at each of its commands, more than $((from - 1))"
done
(( failed == 0 )) && echo "the updater ends what was broken off, wherever it was"

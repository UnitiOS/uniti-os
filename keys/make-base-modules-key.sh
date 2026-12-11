#!/usr/bin/env bash
# Makes the key of the home of the base modules (D-371, D-380, D-385) and
# certifies it with the root, for the purpose "base-modules" only. It signs
# every version of uniti-base from stage 1. Run by the system's owner, in their
# own terminal — never by a coding agent:
#
#   keys/make-base-modules-key.sh <the root's private key file> [folder]
#
# It asks for a new passphrase for this key, then for the root's.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
root="${1:?the path of the root private key}"
dir="${2:-$HOME/uniti-keys}"

mkdir -p "$dir"
[[ ! -e "$dir/base-modules" ]] || { echo "$dir/base-modules exists already. Refusing." >&2; exit 1; }

echo "A new passphrase for the key of the base modules:"
ssh-keygen -t ed25519 -C "uniti-base-modules $(date +%Y-%m-%d)" -f "$dir/base-modules"
if ssh-keygen -y -P "" -f "$dir/base-modules" >/dev/null 2>&1; then
    rm -f "$dir/base-modules" "$dir/base-modules.pub"
    echo "This key must have a passphrase. Nothing kept; run again." >&2
    exit 1
fi
echo "The root's passphrase, to certify it:"
ssh-keygen -s "$root" -I "base-modules-$(date +%Y-%m-%d)" -n base-modules "$dir/base-modules.pub"
cp "$dir/base-modules-cert.pub" "$repo/keys/base-modules-cert.pub"

echo
echo "Made. For the sheet:"
echo "  fingerprint: $(ssh-keygen -l -f "$dir/base-modules.pub")"
echo "  kept in:     $dir/base-modules (encrypted) — and a copy offline"
echo
echo "Next: commit keys/base-modules-cert.pub, through a request to merge."

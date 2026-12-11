#!/usr/bin/env bash
# Makes the root key (D-303, D-380, D-385). Run ONCE, by the system's owner,
# in their own terminal — never by a coding agent:
#
#   keys/make-root.sh [folder]        (default: ~/uniti-keys)
#
# It asks for a passphrase: choose a long one and keep it apart from the key.
# It writes the private key to the folder and its public half to keys/root.pub
# of this repository. Afterwards: copy the private key to two offline places,
# write them on the sheet, and delete it from this machine.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
dir="${1:-$HOME/uniti-keys}"

mkdir -p "$dir"
if [[ -e "$dir/root" || -e "$repo/keys/root.pub" ]]; then
    echo "A root key exists already ($dir/root or keys/root.pub). Refusing to make another." >&2
    exit 1
fi

ssh-keygen -t ed25519 -C "uniti-root $(date +%Y-%m-%d)" -f "$dir/root"

# A root with no passphrase is refused.
if ssh-keygen -y -P "" -f "$dir/root" >/dev/null 2>&1; then
    rm -f "$dir/root" "$dir/root.pub"
    echo "The root key must have a passphrase. Nothing kept; run again." >&2
    exit 1
fi

cp "$dir/root.pub" "$repo/keys/root.pub"
echo
echo "Made. For the sheet:"
echo "  root fingerprint: $(ssh-keygen -l -f "$dir/root.pub")"
echo "  made on:          $(date +%Y-%m-%d)"
echo
echo "Next:"
echo "  1. Copy $dir/root to two offline places (for example two USB sticks kept apart)."
echo "  2. Write on the sheet where each copy is — never the passphrase."
echo "  3. Make CI's key and the key of the base modules (keys/make-ci-key.sh, keys/make-base-modules-key.sh)."
echo "  4. Then delete $dir/root from this machine."

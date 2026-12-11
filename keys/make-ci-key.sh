#!/usr/bin/env bash
# Makes CI's working key for builds of the preview (D-305, D-380, D-385) and
# certifies it with the root, for the purpose "preview-build" only, for one year.
# Run by the system's owner, in their own terminal — never by a coding agent:
#
#   keys/make-ci-key.sh <the root's private key file>
#
# It asks for the root's passphrase. The new private key goes straight into the
# CI service's encrypted secrets (PREVIEW_SIGNING_KEY) through the GitHub CLI,
# and is then destroyed here; its certificate, public, is written to
# keys/ci-preview-cert.pub, to be committed.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
root="${1:?the path of the root private key}"
# shellcheck source=../config/host.env
. "$repo/config/host.env"

command -v gh >/dev/null || { echo "the GitHub CLI (gh) is needed" >&2; exit 1; }
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
umask 077

ssh-keygen -q -t ed25519 -N "" -C "uniti-ci-preview $(date +%Y-%m-%d)" -f "$work/ci"
echo "The root's passphrase, to certify CI's key:"
ssh-keygen -s "$root" -I "ci-preview-$(date +%Y-%m-%d)" -n preview-build -V +52w "$work/ci.pub"

gh secret set PREVIEW_SIGNING_KEY -R "$HOST_OWNER/$HOST_REPO" < "$work/ci"
cp "$work/ci-cert.pub" "$repo/keys/ci-preview-cert.pub"
rm -f "$work/ci"

echo
echo "Made. For the sheet:"
ssh-keygen -L -f "$repo/keys/ci-preview-cert.pub" | sed -n 's/^ *\(Key ID\|Valid\|Principals\).*/  &/p'
echo "  kept in: the CI service's encrypted secrets, PREVIEW_SIGNING_KEY"
echo
echo "Next: commit keys/ci-preview-cert.pub, through a request to merge."

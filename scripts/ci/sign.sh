#!/usr/bin/env bash
# Signs a build for the preview with CI's working key (D-305, D-380).
#   scripts/ci/sign.sh <file>
# The private key comes from the environment (PREVIEW_SIGNING_KEY), set from the
# CI service's encrypted secrets; its certificate, signed by the root for the
# purpose "preview-build", is public and kept in keys/. The signature carries
# the certificate, so it is checked with the root alone.
set -euo pipefail
cd "$(dirname "$0")/../.."

file="${1:?the file to sign}"
: "${PREVIEW_SIGNING_KEY:?no signing key in the environment}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
umask 077
printf '%s\n' "$PREVIEW_SIGNING_KEY" > "$work/key"
cp keys/ci-preview-cert.pub "$work/key-cert.pub"

ssh-keygen -q -Y sign -f "$work/key-cert.pub" -n uniti-preview-build "$file"
echo "signed: $file.sig"

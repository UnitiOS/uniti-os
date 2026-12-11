#!/usr/bin/env bash
# Publishes a signed build for the preview as a release of the repository,
# marked latest, so that installing by pull finds it at a fixed address:
#   <repository>/releases/latest/download/{build.txt, uniti-preview.tar.gz, uniti-preview.tar.gz.sig}
#   scripts/ci/publish.sh <build number> <folder>
# Needs the GitHub CLI and GH_TOKEN with the right to publish, never to push.
set -euo pipefail

build="${1:?the build number}"
dir="${2:?the folder of the build}"

gh release create "preview-$build" \
    --title "Preview build $build" \
    --notes "A build for the preview, signed by CI's working key; trusted by the preview only." \
    --latest \
    "$dir/build.txt" "$dir/uniti-preview.tar.gz" "$dir/uniti-preview.tar.gz.sig"

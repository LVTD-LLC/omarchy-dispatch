#!/usr/bin/env sh
# Install the approved media-kit cover as the homepage and fallback social card.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
cp "$here/../../media-kit/open-graph.png" "$here/../assets/og-image.png"

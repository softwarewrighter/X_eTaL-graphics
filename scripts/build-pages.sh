#!/usr/bin/env bash
# Build the live demo into pages/, which is committed: the Pages
# workflow (.github/workflows/pages.yml) publishes that folder as it is,
# building nothing (as the sibling repositories do).
#   scripts/build-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
command -v trunk >/dev/null || { echo "build-pages: trunk not found (cargo install trunk)" >&2; exit 127; }
# the footer's build stamp (host, commit, time) is made by build.rs:
# run it again so the page names this build
touch "$root/crates/graphics-web/build.rs"
dist="$root/target/web-dist"
rm -rf "$dist"
# file names without hashes, so a new build writes over the last
(cd "$root/web" && trunk build --release --filehash false --public-url ./ > /dev/null)
rm -f "$dist/.trunk-lock"
mkdir -p "$root/pages"
rsync -a --delete "$dist/" "$root/pages/"
touch "$root/pages/.nojekyll"
echo "build-pages: $(find "$root/pages" -type f | wc -l | tr -d ' ') files in pages/; commit pages/ and push to publish"

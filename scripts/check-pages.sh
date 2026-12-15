#!/usr/bin/env bash
# Check the built live page (pages/) in headless Chrome through WebGPU:
# every scene draws with no error and counts frames, the rooms' and the
# instancing scene's keys answer, walking and dragging move the view.
# Screenshots go to target/check-pages/; look at them. Needs Chrome and
# node (22 or later: its WebSocket); serves pages/ on 127.0.0.1:8472.
#   scripts/check-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
[ -x "$chrome" ] || chrome=$(command -v google-chrome || command -v chromium || true)
[ -n "$chrome" ] || { echo "check-pages: no Chrome found (set CHROME)" >&2; exit 127; }
command -v node >/dev/null || { echo "check-pages: node not found" >&2; exit 127; }
serve="$root/target/serve-check"
out="$root/target/check-pages"
rm -rf "$serve" "$out" && mkdir -p "$serve" "$out"
ln -s "$root/pages" "$serve/X_eTaL-graphics"
python3 -m http.server 8472 --bind 127.0.0.1 --directory "$serve" >/dev/null 2>&1 &
server=$!
trap 'kill $server' EXIT
sleep 1
node scripts/check-pages.mjs "$chrome" http://127.0.0.1:8472/X_eTaL-graphics/ "$out"
echo "check-pages: screenshots in $out"

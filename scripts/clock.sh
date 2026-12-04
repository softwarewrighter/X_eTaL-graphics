#!/usr/bin/env bash
# X_eTaL-extensions' clock extension, built in the pinned clone
# (work/extensions/target/release, where xetal-xg looks), for timing
# from X_eTaL: xetal-xg --ext work/extensions/extensions/clock FILE.
#   scripts/clock.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/scripts/pins.sh" >/dev/null
(cd "$root/work/extensions" && cargo build -q --release -p xetal-ext-clock 2>/dev/null) || {
    echo "clock: the build failed (cd work/extensions && cargo build --release -p xetal-ext-clock)" >&2
    exit 1
}
echo "$root/work/extensions/extensions/clock"

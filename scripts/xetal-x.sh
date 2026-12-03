#!/usr/bin/env bash
# xetal-x, X_eTaL-extensions' host, built from the pinned clone in work/
# (scripts/pins.sh) as a release binary at
# work/extensions/target/release/xetal-x; prints its path. reg-rs pins
# the facade's types with it (xetal-x type extension/lib/Graphics.xtl).
#   scripts/xetal-x.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/scripts/pins.sh" >/dev/null
(cd "$root/work/extensions" && cargo build -q --release -p xetal-x 2>/dev/null) || {
    echo "xetal-x: the build failed (cd work/extensions && cargo build --release -p xetal-x)" >&2
    exit 1
}
echo "$root/work/extensions/target/release/xetal-x"

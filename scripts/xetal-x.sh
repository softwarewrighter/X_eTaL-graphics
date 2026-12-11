#!/usr/bin/env bash
# xetal-x, X_eTaL-extensions' host, built from the pinned clone in work/
# (scripts/pins.sh) as a release binary at
# work/extensions/target/release/xetal-x; prints its path. It builds
# only on the X_eTaL the extensions pin: when XETAL_COMMIT runs ahead of
# it (scripts/repin-xetal.sh), use xetal-xg (just host build) instead.
#   scripts/xetal-x.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/scripts/pins.sh" >/dev/null
(cd "$root/work/extensions" && cargo build -q --release -p xetal-x 2>/dev/null) || {
    echo "xetal-x: the build failed (cd work/extensions && cargo build --release -p xetal-x);" \
        "it builds only on the X_eTaL the extensions pin, and XETAL_COMMIT may be ahead of it:" \
        "use xetal-xg (just host build)" >&2
    exit 1
}
echo "$root/work/extensions/target/release/xetal-x"

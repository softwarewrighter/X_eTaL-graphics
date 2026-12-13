#!/usr/bin/env bash
# Wrap reg-rs so baselines live in the repo under reg/.
#   scripts/reg.sh run            # build, then run every baseline
#   scripts/reg.sh <reg-rs args>  # any other reg-rs command
# Baseline commands run from the repo root against target/debug/xetal-gfx,
# the pinned xetal-x (work/extensions/target/release/xetal-x) and
# xetal-xg (host/target/release/xetal-xg), and X_eTaL-extensions' clock
# built in the pinned clone (scripts/clock.sh).
# Commit reg/*.rgt, reg/*.out, reg/*.err; reg/*.tdb* are caches.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
export REG_RS_DATA_DIR="$root/reg"
command -v reg-rs >/dev/null || { echo "reg-rs not found on PATH" >&2; exit 127; }
[ "${GATE_BUILT:-}" = 1 ] || cargo build -q -p graphics-native
scripts/xetal-x.sh >/dev/null
scripts/host.sh build >/dev/null
scripts/clock.sh >/dev/null
if [ "${1:-}" = "run" ] && [ "$#" -eq 1 ]; then
    exec reg-rs run -p .rgt --parallel
fi
exec reg-rs "$@"

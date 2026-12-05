#!/usr/bin/env bash
# The benchmark lab from X_eTaL: bench/bench.xtl through xetal-xg (with
# the clock extension) on one backend and driver, offscreen; its lines
# and this machine's environment (xetal-gfx bench --environment) kept
# as bench/results/STAMP-HOST-DRIVER-xtl.json (docs/bench.md).
# Usage: scripts/bench-xtl.sh [DRIVER]   (as scripts/bench.sh takes)
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
driver=${1:-auto}
mode=xtl
. scripts/bench-env.sh
clock="$(scripts/clock.sh)"
bin="$(scripts/host.sh build)"
cargo build -q --release -p graphics-native
mkdir -p work/bench
program=work/bench/bench-$driver.xtl
sed "s/gx:o_pen! \"auto\"/gx:o_pen! \"$backend\"/" bench/bench.xtl >"$program"
XETAL_HEADLESS=1 "$bin" --ext "$clock" "$program" | tee work/bench/bench-$driver.out
./target/release/xetal-gfx --backend "$backend" bench --environment --size 960x720 \
    --screen-shared "$shared" >work/bench/environment-$driver.json
mkdir -p bench/results
python3 scripts/bench-xtl-json.py work/bench/environment-$driver.json \
    work/bench/bench-$driver.out >"$out"
echo "wrote $out"

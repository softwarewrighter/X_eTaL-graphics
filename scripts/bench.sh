#!/bin/sh
# The benchmark lab: xetal-gfx bench on one backend and driver, its JSON
# kept as bench/results/STAMP-HOST-DRIVER-MODE.json (docs/bench.md).
# Usage: scripts/bench.sh [DRIVER] [MODE] [xetal-gfx bench options...]
#   DRIVER: auto, metal, vulkan, gl, dx12; kk or mvk (macOS: Vulkan
#           through KosmicKrisp or MoltenVK); lavapipe (Linux: Mesa's
#           Vulkan software driver)
#   MODE:   offscreen (default) or window
set -eu
driver=${1:-auto}
mode=${2:-offscreen}
[ $# -gt 0 ] && shift
[ $# -gt 0 ] && shift
. "$(dirname "$0")/bench-env.sh"
cargo build -q --release -p graphics-native
exec ./target/release/xetal-gfx --backend "$backend" bench --mode "$mode" \
    --screen-shared "$shared" --out "$out" "$@"

#!/bin/sh
# Metal vs Vulkan over Metal (KosmicKrisp, MoltenVK) on this Mac: the
# triangle and the cube in a window, vsync off, same size, release
# build, SECONDS each (default 10). Writes work/runs/SCENE-TAG.json and
# prints a table. Run it at the machine, unlocked, with no Screen
# Sharing session connected (a shared screen caps every backend at
# about twice the refresh rate).
set -eu
cd "$(dirname "$0")/.."
secs=${1:-10}
kk=/opt/homebrew/share/vulkan/icd.d/kosmickrisp_mesa_icd.aarch64.json
mvk=/opt/homebrew/etc/vulkan/icd.d/MoltenVK_icd.json
cargo build -q --release -p graphics-native
gfx=./target/release/xetal-gfx
mkdir -p work/runs
for scene in triangle cube; do
    $gfx --backend metal demo $scene --vsync off --seconds "$secs" --json-metrics work/runs/$scene-metal.json >/dev/null
    VK_DRIVER_FILES=$kk $gfx --backend vulkan demo $scene --vsync off --seconds "$secs" --json-metrics work/runs/$scene-kk.json >/dev/null
    VK_DRIVER_FILES=$mvk $gfx --backend vulkan demo $scene --vsync off --seconds "$secs" --json-metrics work/runs/$scene-mvk.json >/dev/null
done
python3 -I - work/runs/*-metal.json work/runs/*-kk.json work/runs/*-mvk.json <<'PY'
import json, sys
print("| Scene | Backend | Driver | Size | Frames | fps | mean ms | p50 ms | p99 ms | 1% low fps |")
print("| ----- | ------- | ------ | ---- | ------ | --- | ------- | ------ | ------ | ---------- |")
for path in sorted(sys.argv[1:]):
    r = json.load(open(path))
    print(f"| {r['scene']} | {r['backend']} | {r['driver'] or 'not reported'} | {r['width']}x{r['height']} "
          f"| {r['frames']} | {r['fps']:.1f} | {r['mean_ms']:.2f} | {r['p50_ms']:.2f} | {r['p99_ms']:.2f} | {r['low_1pct_fps']:.1f} |")
PY

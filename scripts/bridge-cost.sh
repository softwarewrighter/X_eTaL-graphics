#!/usr/bin/env bash
# What a frame's calls cost over the bridge (docs/bridge-cost.md):
# demos/bridge-cost.xtl through xetal-xg with X_eTaL-extensions' clock
# (built in the pinned clone), then the same operations timed in Rust
# with no bridge (graphics-ops' ops_cost example). Release builds.
#   scripts/bridge-cost.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/scripts/pins.sh" >/dev/null
"$root/scripts/clock.sh" >/dev/null
bin="$("$root/scripts/host.sh" build)"
cd "$root"
echo "== from X_eTaL, over the bridge"
"$bin" --ext work/extensions/extensions/clock demos/bridge-cost.xtl
echo "== from Rust, no bridge"
cargo run -q --release -p graphics-ops --example ops_cost

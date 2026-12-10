#!/usr/bin/env bash
# Write levels/rooms.glb from levels/rooms.map (the rooms scene's
# meshes; crates/graphics-rooms). Its test fails until the two agree.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo run -q -p graphics-rooms --bin rooms-glb -- levels/rooms.map levels/rooms.glb

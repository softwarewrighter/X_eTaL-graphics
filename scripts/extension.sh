#!/usr/bin/env bash
# The graphics extension (extension/): its own workspace, built on the
# pinned X_eTaL-extensions that scripts/pins.sh puts in work/. Checks
# format and clippy, then runs its tests: the package loaded by
# xetal-ext-loader as a shared library and linked statically.
#   scripts/extension.sh          pins, fmt check, clippy, tests
#   scripts/extension.sh build    pins, then the shared library (debug)
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/scripts/pins.sh" >/dev/null
cd "$root/extension/rust"
if [ "${1:-}" = build ]; then
    exec cargo build
fi
cargo fmt -- --check
cargo clippy -q --all-targets --all-features -- -D warnings
cargo test -q
echo "extension: ok (graphics package loads both ways; its tests pass)"

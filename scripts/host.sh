#!/usr/bin/env bash
# xetal-xg (host/): xetal-x with the graphics package linked in, its
# own workspace built on the pinned X_eTaL-extensions and X_eTaL that
# scripts/pins.sh puts in work/ (docs/plan.md P12).
#   scripts/host.sh             pins, fmt check, clippy, tests
#   scripts/host.sh build       pins, then the release binary; prints its path
#   scripts/host.sh run ARGS    build, then run xetal-xg with ARGS
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/scripts/pins.sh" >/dev/null
cd "$root/host"
bin="$root/host/target/release/xetal-xg"
case "${1:-}" in
    build)
        cargo build -q --release
        echo "$bin"
        ;;
    run)
        shift
        cargo build -q --release
        cd "$root"
        exec "$bin" "$@"
        ;;
    *)
        cargo fmt -- --check
        cargo clippy -q --all-targets --all-features -- -D warnings
        cargo test -q
        echo "host: ok (xetal-xg builds with graphics linked in)"
        ;;
esac

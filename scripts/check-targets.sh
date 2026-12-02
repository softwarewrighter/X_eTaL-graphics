#!/usr/bin/env bash
# cargo check the workspace for every platform target this host can
# check (plan P6), so a change made on one host cannot quietly break
# another. A target that is not installed is installed with rustup
# (--no-install to skip instead); one that cannot be checked from this
# host is skipped with a message, never counted as passing.
#   scripts/check-targets.sh [--no-install] [TARGET...]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
mkdir -p work
install=1
if [ "${1:-}" = "--no-install" ]; then install=0; shift; fi
targets=("$@")
[ ${#targets[@]} -gt 0 ] || targets=(
    aarch64-apple-darwin
    x86_64-unknown-linux-gnu
    x86_64-pc-windows-gnu
    aarch64-linux-android
    wasm32-unknown-unknown
)
command -v rustup >/dev/null || { echo "check-targets: rustup not found" >&2; exit 127; }
installed="$(rustup target list --installed)"
failed=0 checked=0 skipped=0
for t in "${targets[@]}"; do
    if ! grep -qx "$t" <<<"$installed"; then
        if [ "$install" = 1 ] && rustup target add "$t" >/dev/null 2>&1; then
            echo "check-targets: installed $t"
        else
            echo "check-targets: SKIP $t (not installed)"; skipped=$((skipped + 1)); continue
        fi
    fi
    if cargo check -q --workspace --all-targets --target "$t" 2>"work/check-$t.log"; then
        echo "check-targets: ok   $t"; checked=$((checked + 1))
    else
        echo "check-targets: FAIL $t (work/check-$t.log)"; failed=$((failed + 1))
    fi
done
echo "check-targets: $checked ok, $failed failed, $skipped skipped"
[ "$failed" = 0 ]

#!/usr/bin/env bash
# The gate: run when a step closes (CLAUDE.md "Checks").
#   fmt check, clippy -D warnings, all tests, reg-rs goldens, the other
#   platform targets, CHANGES.md form, ASCII-only markdown, sw-checklist.
# Every check runs; the summary names the ones that failed.
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
failed=()
step() {
    local name="$1"; shift
    echo "== $name"
    if "$@"; then echo "   ok"; else echo "   FAILED: $name"; failed+=("$name"); fi
}
optional() {
    if command -v "$1" >/dev/null; then step "$1" "$@"; else echo "== $1: SKIP (not installed)"; fi
}
step fmt cargo fmt --all -- --check
step clippy cargo clippy -q --workspace --all-targets --all-features -- -D warnings
step test cargo test -q --workspace
cargo build -q -p graphics-native && export GATE_BUILT=1
step reg scripts/reg.sh run
step targets scripts/check-targets.sh --no-install
step changes python3 scripts/check-changes.py
step pins scripts/pins.sh --check
step extension scripts/extension.sh
step host scripts/host.sh
optional sw-markdown-checker -f "docs/*.md"
optional sw-markdown-checker -f README.md
optional sw-markdown-checker -f CHANGES.md
if command -v sw-checklist >/dev/null; then step sw-checklist scripts/checklist.sh; else echo "== sw-checklist: SKIP (not installed)"; fi
if [ ${#failed[@]} -gt 0 ]; then
    echo "gate: FAILED: ${failed[*]}"; exit 1
fi
echo "gate: all checks passed"

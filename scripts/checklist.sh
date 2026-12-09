#!/usr/bin/env bash
# sw-checklist over this repository's own code: the root workspace
# (crates/), and host/ and extension/rust/, each from its own directory
# (where sw-checklist finds that workspace's target/release binaries).
# From the root it also walks the pinned clones in work/, X_eTaL's and
# X_eTaL-extensions' (never changed here, CLAUDE.md rule 9), and the
# nested workspaces; those results are left out of the root's run. A
# failure in a crate of ours fails the check.
#   scripts/checklist.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
nested=(host extension/rust)
# the release binaries its Binary Check looks for
cargo build -q --release -p graphics-native
scripts/host.sh build >/dev/null 2>&1

# The names of the crates under DIRS (their Cargo.toml files).
names() {
    find "$@" -name Cargo.toml -not -path "*/target/*" 2>/dev/null |
        xargs sed -n 's/^name *= *"\(.*\)"/\1/p' | sort -u
}

# sw-checklist's failures for DIR, minus those of crates named in SKIP.
failures() {
    local dir="$1" skip="$2" line name
    (cd "$dir" && sw-checklist -v . 2>&1 || true) | sed 's/\x1b\[[0-9;]*m//g' |
        grep '\[FAIL\]' | while IFS= read -r line; do
            name=$(sed -n 's/^\[FAIL\] [^[]*\[\([^]]*\)\].*/\1/p' <<<"$line")
            grep -qxF "$name" <<<"$skip" || echo "$line"
        done || true
}

ours=$(failures . "$(names work "${nested[@]}")")
for dir in "${nested[@]}"; do
    ours+=$'\n'$(failures "$dir" "")
done
ours=$(grep . <<<"$ours" || true)
if [ -n "$ours" ]; then
    echo "$ours"
    exit 1
fi
echo "sw-checklist: ok (crates/, ${nested[*]}; work/ left out)"

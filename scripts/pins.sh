#!/usr/bin/env bash
# X_eTaL and X_eTaL-extensions at their pinned commits (CLAUDE.md rule 9).
#   scripts/pins.sh          clone (or update) work/extensions at EXTENSIONS_COMMIT
#                            and X_eTaL at XETAL_COMMIT where extensions' crates
#                            expect it (work/extensions/work/xetal, gitignored
#                            there, as its scripts/xetal.sh does), check they pair
#                            and are unedited, and build the extension SDK and loader
#   scripts/pins.sh --check  check the pins only (for the gate): both name real
#                            commits, and the X_eTaL the pinned extensions pin is
#                            XETAL_COMMIT or an ancestor of it (ours may run ahead:
#                            the extensions' SDK and loader must still build on it);
#                            skips when ../X_eTaL-extensions is not checked out
# Clones come from the sibling checkouts (../X_eTaL, ../X_eTaL-extensions) when
# they hold the commit, else from GitHub. The pinned copies are never edited:
# needs go in docs/xetal-asks.md.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
ext_pin=$(cat EXTENSIONS_COMMIT)
xetal_pin=$(cat XETAL_COMMIT)

# the commit a pinned checkout of extensions pins X_eTaL at
paired() { git -C "$1" show "$ext_pin:XETAL_COMMIT" | tr -d '[:space:]'; }

# ahead REPO WANT: XETAL_COMMIT is WANT (the extensions' X_eTaL) or after it
ahead() {
    git -C "$1" cat-file -e "$xetal_pin^{commit}" 2>/dev/null || {
        echo "pins: XETAL_COMMIT $xetal_pin is not in $1 (git -C $1 fetch)" >&2
        exit 1
    }
    git -C "$1" merge-base --is-ancestor "$2" "$xetal_pin" || {
        echo "pins: extensions $ext_pin pins X_eTaL $2, which XETAL_COMMIT $xetal_pin is not at or after" >&2
        exit 1
    }
}

if [ "${1:-}" = --check ]; then
    sibling=../X_eTaL-extensions
    if [ ! -d "$sibling/.git" ]; then
        echo "pins: SKIP (no $sibling checkout)"
        exit 0
    fi
    git -C "$sibling" cat-file -e "$ext_pin^{commit}" 2>/dev/null || {
        echo "pins: EXTENSIONS_COMMIT $ext_pin is not in $sibling (git -C $sibling fetch)" >&2
        exit 1
    }
    want=$(paired "$sibling")
    [ -d ../X_eTaL/.git ] || { echo "pins: SKIP (no ../X_eTaL checkout)"; exit 0; }
    ahead ../X_eTaL "$want"
    echo "pins: ok (extensions ${ext_pin:0:8} pins X_eTaL ${want:0:8}; ours ${xetal_pin:0:8})"
    exit 0
fi

# clone_at DIR SIBLING URL COMMIT: DIR at COMMIT, detached and unedited
clone_at() {
    local dir=$1 sibling=$2 url=$3 commit=$4
    if [ ! -d "$dir/.git" ]; then
        local from=$url
        git -C "$sibling" cat-file -e "$commit^{commit}" 2>/dev/null && from=$sibling
        git clone -q "$from" "$dir"
    fi
    git -C "$dir" cat-file -e "$commit^{commit}" 2>/dev/null || git -C "$dir" fetch -q "$url"
    # Cargo.lock is rewritten by a build when XETAL_COMMIT runs ahead of
    # the extensions' own pin; it is put back, never counted as an edit
    git -C "$dir" checkout -q -- Cargo.lock 2>/dev/null || true
    git -C "$dir" checkout -q --detach "$commit"
    [ -z "$(git -C "$dir" status --porcelain)" ] || {
        echo "pins: $dir has edits; pinned copies are never edited" >&2
        exit 1
    }
}

mkdir -p work
clone_at work/extensions ../X_eTaL-extensions https://github.com/softwarewrighter/X_eTaL-extensions.git "$ext_pin"
mkdir -p work/extensions/work
clone_at work/extensions/work/xetal ../X_eTaL https://github.com/softwarewrighter/X_eTaL.git "$xetal_pin"
want=$(paired work/extensions)
git -C work/extensions/work/xetal cat-file -e "$want^{commit}" 2>/dev/null ||
    git -C work/extensions/work/xetal fetch -q https://github.com/softwarewrighter/X_eTaL.git
ahead work/extensions/work/xetal "$want"
(cd work/extensions && cargo check -q -p xetal-ext-sdk -p xetal-ext-loader)
echo "pins: ok: work/extensions at ${ext_pin:0:8}, its work/xetal at ${xetal_pin:0:8}; SDK and loader build"

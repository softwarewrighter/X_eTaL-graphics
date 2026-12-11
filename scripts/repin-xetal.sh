#!/usr/bin/env bash
# Move XETAL_COMMIT to a newer X_eTaL (it may run ahead of the X_eTaL
# X_eTaL-extensions pins; scripts/pins.sh checks it is at or after it).
#   scripts/repin-xetal.sh          to ../X_eTaL's origin/main, fetched first
#   scripts/repin-xetal.sh REF      to REF (a commit, tag or branch there)
# Then puts the pinned copy in work/ there, builds the extensions' SDK and
# loader on it, and builds xetal-xg. Commit XETAL_COMMIT with what the
# move needed; run just gate before.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
xetal=../X_eTaL
[ -d "$xetal/.git" ] || { echo "repin-xetal: no $xetal checkout" >&2; exit 1; }
ref=${1:-origin/main}
git -C "$xetal" fetch -q origin
commit=$(git -C "$xetal" rev-parse --verify "$ref^{commit}") || {
    echo "repin-xetal: $ref is not a commit in $xetal" >&2
    exit 1
}
old=$(tr -d '[:space:]' < XETAL_COMMIT)
if [ "$old" = "$commit" ]; then
    echo "repin-xetal: XETAL_COMMIT is already ${commit:0:8}"
    exit 0
fi
echo "$commit" > XETAL_COMMIT
scripts/pins.sh
scripts/host.sh build >/dev/null
echo "repin-xetal: X_eTaL ${old:0:8} -> ${commit:0:8} ($(git -C "$xetal" rev-list --count "$old..$commit") commits); now just gate"

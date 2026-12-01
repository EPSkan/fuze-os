#!/bin/bash
# A partial commit must still count callers in new files outside its temporary index.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools node

# Hooks export their repository paths; the fixture must own its index.
while IFS= read -r variable; do unset "$variable"; done < <(git rev-parse --local-env-vars)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/test/lint.d" "$scratch/shell"
cp "$ROOT/test/lib.sh" "$scratch/test/lib.sh"
cp "$ROOT/test/lint.d/dead-code.sh" "$scratch/test/lint.d/dead-code.sh"
git init -q "$scratch"
printf 'function choose() { return 1 }\nmodule.exports = { choose }\n' > "$scratch/shell/model.js"
git -C "$scratch" add shell/model.js
printf 'Item { property var result: Model.choose() }\n' > "$scratch/shell/Model.qml"
bash "$scratch/test/lint.d/dead-code.sh" > "$scratch/output" 2>&1 || fail "dead code: an untracked caller was ignored" "$(cat "$scratch/output")"
rm "$scratch/shell/Model.qml"
bash "$scratch/test/lint.d/dead-code.sh" > "$scratch/output" 2>&1 && fail "dead code: an orphaned export was accepted"
pass "dead code: untracked callers count, orphaned exports stay rejected"

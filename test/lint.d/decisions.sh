#!/bin/bash
# What changes the shape of the project comes with its ADR, in the same change (AGENTS.md): a
# dependency (crate, package), a service, a top-level folder, a new kind of file. Checked on what
# is being committed (the pre-commit hook), or on a branch since FUZE_BASE (before merging it).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

cd "$ROOT"
if [[ -n ${FUZE_BASE:-} ]]; then
  range=("$FUZE_BASE...HEAD")
else
  range=(--cached)
fi
changed=$(git diff --name-only --diff-filter=AM "${range[@]}")
added=$(git diff --name-only --diff-filter=A "${range[@]}")
[[ -n $changed ]] || { pass "decisions: nothing to check"; exit 0; }

reasons=""
# A line added to the dependencies of a crate.
for manifest in $(grep -E '(^|/)Cargo\.toml$' <<<"$changed" || true); do
  git diff "${range[@]}" -- "$manifest" | grep -qE '^\+[a-zA-Z0-9_-]+ *=' && reasons+="new crate in $manifest"$'\n'
done
# A package or a service added to what the system installs and starts.
for list in $(grep -E '^packaging/(packages|services)\.' <<<"$changed" || true); do
  git diff "${range[@]}" -- "$list" | grep -qE '^\+[^+#[:space:]]' && reasons+="new entry in $list"$'\n'
done
for file in $added; do
  top=${file%%/*}
  [[ $file != */* ]] && continue
  git ls-tree -d --name-only HEAD -- "$top" | grep -qx "$top" || reasons+="new top-level folder $top/"$'\n'
  extension=${file##*.}
  [[ $file == *.* && $extension != */* ]] || continue
  git ls-files -- "*.$extension" ":!$file" | grep -q . || reasons+="new kind of file .$extension ($file)"$'\n'
done
reasons=$(sort -u <<<"$reasons" | sed '/^$/d')

if [[ -n $reasons ]] && ! grep -qE '^docs/decisions/[0-9]{4}-.+\.md$' <<<"$changed"; then
  fail "a structural change needs its ADR in docs/decisions/, in the same change" "$reasons"
fi
pass "decisions: structural changes come with their ADR"

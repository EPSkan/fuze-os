#!/bin/bash
# Reapplying the appearance is safe twice and preserves every user override.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
mkdir -p "$probe/.config/fuze"
printf '# User choice\naccent = "purple"\n' >"$probe/.config/fuze/appearance.toml"
original=$(cat "$probe/.config/fuze/appearance.toml")
fuze() {
  [[ $* == appearance ]] || return 1
  printf 'applied\n' >>"$HOME/applied"
}
for _attempt in 1 2; do
  HOME=$probe source "$ROOT/migrations/1791374400.sh"
done
[[ $(cat "$probe/.config/fuze/appearance.toml") == "$original" ]] || fail "appearance migration changed user choices"
(( $(wc -l <"$probe/applied") == 2 )) || fail "appearance migration did not apply twice"
pass "appearance migration: applied twice, user choices preserved"

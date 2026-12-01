#!/bin/bash
# The commit-msg hook takes Conventional Commits with a scope, and refuses the rest.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

message=$(mktemp)
trap 'rm -f "$message"' EXIT
check() {
  printf '%s\n' "$2" >"$message"
  local got=refused
  "$ROOT/.githooks/commit-msg" "$message" 2>/dev/null && got=accepted
  [[ $got == "$1" ]] || fail "commit-msg" "\"$2\" $got, expected $1"
}
check accepted "feat(shell): the dock keeps its order"
check accepted "fix(tools,test)!: one scope or several"
check accepted "Merge branch 'bar'"
check refused "feat: no scope"
check refused "The hover only in sidebars"
check refused "wip: later"
pass "commit-msg: format enforced"

#!/bin/bash
# SSH consumes stdin unless detached from the window list: cleanup must close every new window.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../vm.d/lib.sh"

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
vm() {
  if [[ $* == *"clients -j"* ]]; then
    printf '%s\n' 0x1 0x2 0x3
  else
    cat >/dev/null
    printf '%s\n' "$*" >> "$scratch/closed"
  fi
}
close_new test.app 0x1
(( $(wc -l < "$scratch/closed") == 2 )) || fail "acceptance helpers: cleanup left a new window open"
grep -q 'address:0x2' "$scratch/closed" || fail "acceptance helpers: did not close the first new window"
grep -q 'address:0x3' "$scratch/closed" || fail "acceptance helpers: did not close the last new window"
! grep -q 'address:0x1' "$scratch/closed" || fail "acceptance helpers: closed an existing window"
pass "acceptance helpers: closes all new windows and preserves existing ones"

#!/bin/bash
# An ADR is cited by its number: two decisions sharing one make every citation ambiguous.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

duplicates=$(git -C "$ROOT" ls-files -- docs/decisions | cut -d/ -f3 | cut -c1-4 | sort | uniq -d)
[[ -z $duplicates ]] || fail "two ADRs share a number in docs/decisions/" "$duplicates"
pass "adr numbers: every ADR has its own number"

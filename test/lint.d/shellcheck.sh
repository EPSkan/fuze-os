#!/bin/bash
# Every bash file passes shellcheck.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

mapfile -t files < <(bash_files)
(( ${#files[@]} )) || { pass "shellcheck: no bash files"; exit 0; }

cd "$ROOT"
output=$(shellcheck -s bash -x "${files[@]}" 2>&1) || fail "shellcheck" "$output"
pass "shellcheck: ${#files[@]} files"

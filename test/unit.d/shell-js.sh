#!/bin/bash
# Shell logic (plain .js modules) tested with Node, no compositor needed.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools node

output=$(node --test --test-reporter=tap "$ROOT"/test/unit.d/shell/*.test.js 2>&1) || fail "shell-js" "$output"
pass "shell-js: $(grep -oE '^# pass [0-9]+' <<<"$output" | cut -d' ' -f3) tests"

#!/bin/bash
# Docs use commas, colons or parentheses, never em or en dashes.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(repo_grep -nE '—|–' -- '*.md')

[[ -z $hits ]] || fail "em/en dash in docs" "$hits"
pass "prose: no em/en dash in docs"

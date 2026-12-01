#!/bin/bash
# Git keeps history: no backup, old or versioned copies of files.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(repo_files . | grep -iE '(^|[/._-])(old|bak|backup|copy|new|v[0-9]+)([._-]|$)|~$|\.orig$|\.rej$') || true
[[ -z $hits ]] || fail "leftover copy in the repo" "$hits"
pass "vestiges: no leftover copies"

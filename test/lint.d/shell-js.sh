#!/bin/bash
# The shell's JavaScript runs in Qt's engine, which refuses object spread ({ ...x }) where Node,
# and so the unit tests, accept it: one such line stops the whole shell from loading.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(repo_grep -nE '\{[[:space:]]*\.\.\.[A-Za-z_(]' -- 'shell/*.js' 'shell/*.qml')

[[ -z $hits ]] || fail "object spread in the shell, Qt cannot run it (use Object.assign)" "$hits"
pass "shell js: no object spread"

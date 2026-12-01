#!/bin/bash
# Code reads as written by the project: no marker an assistant or a tool left in it.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

# git grep's regex has no \b on every platform: the word edges are spelled out.
edge='[^[:alnum:]_]'
pattern="(^|$edge)(ponytail:|caveman($edge|\$))|[Gg]enerated (by|with) (Claude|ChatGPT|Copilot|an? AI)|Co-Authored-By: (Claude|Copilot)|As an AI($edge|\$)"
hits=$(repo_grep -nE "$pattern" -- ':!test/lint.d/tool-marks.sh')

[[ -z $hits ]] || fail "assistant or tool marker in the code (write it as the project would)" "$hits"
pass "tool marks: none left in the code"

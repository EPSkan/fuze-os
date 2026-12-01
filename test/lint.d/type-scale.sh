#!/bin/bash
# Text in the shell takes a named style of the theme's type ramp (tokens.font.px.<name>), never a
# number or `font.size - 2`: one size setting must move every text together (themes/fuze/theme.toml, [font.scale]).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(repo_grep -nE 'pixelSize:|font\.size[[:space:]]*[-+*/]' -- 'shell/*.qml' 'shell/*.js' \
  | { grep -vE 'font\.px\.|pixelSize:[[:space:]]*root\.pixelSize' || true; })

[[ -z $hits ]] || fail "text size outside the type ramp (use tokens.font.px.<style>)" "$hits"
pass "type scale: every shell text takes a named style"

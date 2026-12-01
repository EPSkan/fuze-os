#!/bin/bash
# The island is black in both modes: its views may only use island_* colors, whose contrast
# themes/contrast.toml checks. A plain `text` token is dark in light mode, invisible on the island.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

# Token by token, not line by line: `a ? color.text : color.island_text` must still fail.
hits=$(repo_grep -noE 'tokens\.color\.[a-z_]+' -- 'shell/Island/*.qml' | { grep -vE ':tokens\.color\.island' || true; })

[[ -z $hits ]] || fail "island view uses a color that is not an island token" "$hits"
pass "island tokens: island views only use island colors"

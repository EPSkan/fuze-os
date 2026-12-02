#!/bin/bash
# The island's views only use island_* colors and the accent, the pairs themes/contrast.toml
# checks on the island's surface. A plain `text` token is checked on other surfaces, not on it.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

# Token by token, not line by line: `a ? color.text : color.island_text` must still fail.
hits=$(repo_grep -noE 'tokens\.color\.[a-z_]+' -- 'shell/Island/*.qml' | { grep -vE ':tokens\.color\.(island|accent(_text)?$)' || true; })

[[ -z $hits ]] || fail "island view uses a color that is neither an island token nor the accent" "$hits"
pass "island tokens: island views only use island colors and the accent"

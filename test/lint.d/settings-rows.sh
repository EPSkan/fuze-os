#!/bin/bash
# One row per role in Settings and its apps (AGENTS.md, Design): settings/src/rows.rs builds every
# row, a page only adds what it does at its end. A row built by hand is how the Wi-Fi and Bluetooth
# pages came to list the same kind of thing two ways.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(git -C "$ROOT" grep --untracked -nE 'ActionRow::(builder|new)\(|add_prefix\(&(crate::)?glyph|tr\("(Connected|Not connected|Searching…)"\)' \
  -- 'settings/src/*.rs' ':!settings/src/rows.rs') || true
[[ -z $hits ]] || fail "a row or a connection state built by hand: use settings/src/rows.rs" "$hits"
pass "settings rows: every row comes from settings/src/rows.rs"

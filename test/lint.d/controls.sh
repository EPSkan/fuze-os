#!/bin/bash
# One dropdown, one segmented choice and one dialog in Settings and its apps: those of
# settings/src/controls.rs, which give every dialog an answer to Enter and move a choice back when
# it cannot be stored.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(git -C "$ROOT" grep -nE '(ComboRow|ToggleGroup|AlertDialog|FileDialog)::(builder|new)' -- '*.rs' ':!settings/src/controls.rs') || true
[[ -z $hits ]] || fail "dropdown, segmented choice or dialog outside settings/src/controls.rs, use crate::controls" "$hits"
pass "controls: every dropdown and dialog comes from settings/src/controls.rs"

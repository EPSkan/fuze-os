#!/bin/bash
# One switch in the whole OS: the morph toggle of settings/src/toggle.rs, which also moves back when
# its change cannot be stored. A stock GTK or libadwaita switch would look and behave apart.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(git -C "$ROOT" grep -nwE 'SwitchRow|gtk::Switch' -- '*.rs' ':!settings/src/toggle.rs') || true
[[ -z $hits ]] || fail "stock switch outside settings/src/toggle.rs, use crate::toggle" "$hits"
pass "toggle: every switch is the morph toggle"

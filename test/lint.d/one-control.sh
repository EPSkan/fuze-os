#!/bin/bash
# One control per role (AGENTS.md, Design): a hover or a text field drawn outside its component is
# a second drawing of the role. The island at rest lights its whole shape under the pointer, and
# a desk's drop its own: shapes no component shares.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(git -C "$ROOT" grep --untracked -nE 'hoverEnabled|TextInput \{' -- 'shell/*.qml' \
  ':!shell/Commons/IconButton.qml' ':!shell/Island/TextButton.qml' ':!shell/Island/Slider.qml' \
  ':!shell/Commons/Field.qml' ':!shell/Island/Workspaces.qml') || true
[[ -z $hits ]] || fail "a hover or a text field drawn by hand: use IconButton, TextButton, Slider, Field or HoverRow" "$hits"
pass "one control per role: hovers and text fields come from their components"

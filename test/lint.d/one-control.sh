#!/bin/bash
# One control per role (AGENTS.md, Design): a hover or a text field drawn outside its component is
# a second drawing of the role. The bar's capsules and Spotlight's budding buttons light a glyph
# under the pointer, a shape no component shares.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(git -C "$ROOT" grep --untracked -nE 'hoverEnabled|TextInput \{' -- 'shell/*.qml' \
  ':!shell/Commons/IconButton.qml' ':!shell/Island/TextButton.qml' ':!shell/Island/Slider.qml' \
  ':!shell/Commons/Field.qml' ':!shell/Island/Bar.qml' ':!shell/Island/Workspaces.qml' \
  ':!shell/Commons/Bubbles.qml') || true
[[ -z $hits ]] || fail "a hover or a text field drawn by hand: use IconButton, TextButton, Slider, Field or HoverRow" "$hits"
pass "one control per role: hovers and text fields come from their components"

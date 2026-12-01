#!/bin/bash
# Application drawings come from MacTahoe, else the app's declared icon, read in one place only:
# AppIcons.qml. No theme glyph override (ADR 0017).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(repo_grep -nE 'Quickshell\.iconPath|IconImage|image://icon' -- 'shell/*.qml' 'shell/*.js' ':!shell/Commons/AppIcons.qml')

[[ -z $hits ]] || fail "app icon from the system theme outside AppIcons" "$hits"

hits=$(grep -rn 'app_icons' "$ROOT/shell" "$ROOT/themes" || true)
[[ -z $hits ]] || fail "themes must not override application drawings" "$hits"
pass "app icons: one resolver, no theme glyph override"

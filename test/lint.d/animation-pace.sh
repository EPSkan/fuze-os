#!/bin/bash
# The pace is worked out once, in Settings.qml, with the motion that turning animations off sets to
# 0. A view reading animation.pace itself keeps moving when they are off.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(git -C "$ROOT" grep -n 'animation\.pace' -- 'shell/*.qml' 'shell/*.js' ':!shell/Commons/Settings.qml') || true
[[ -z $hits ]] || fail "animation.pace read outside Settings.qml, use Settings.pace" "$hits"
pass "animation pace: only Settings.qml reads animation.pace"

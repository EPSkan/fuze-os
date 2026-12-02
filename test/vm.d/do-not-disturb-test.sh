#!/bin/bash
# Do not disturb, in the notification history, is the shell's switch: a click and the keyboard
# both turn it.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

mode='fuze-shell ipc call island mode'
dnd='fuze config get notifications.do_not_disturb'
cleanup() {
  # Off the island: a level or a notification under the pointer would stay.
  "$ROOT/tools/vm" move "$(( x + width / 2 ))" "$(( y + 500 ))" >/dev/null 2>&1 || true
  vm 'fuze config reset notifications.do_not_disturb' >/dev/null 2>&1 || true
  [[ $(vm "$mode" 2>/dev/null) == center ]] && vm 'fuze-shell ipc call notifications toggle' >/dev/null 2>&1 || true
}
read -r x y width < <(vm "hyprctl monitors -j | jq -r '.[] | select(.focused) | \"\(.x) \(.y) \((.width / .scale) | floor)\"'")
trap cleanup EXIT

vm 'fuze config set notifications.do_not_disturb false'
theme() { vm "fuze config get theme.$1"; }
# The switch ends the history's first row, under the way back, on the island's right padding.
right=$(( x + width / 2 + $(theme island.notification_width) / 2 - $(theme toggle.width) / 2 ))
top=$(( y + $(theme island.padding) / 2 + $(theme icon.size) * 7 / 4 + $(theme island.gap) / 2 + $(theme island.row_height) / 2 ))

vm 'fuze-shell ipc call notifications toggle'
wait_for center "$mode" || fail "do not disturb: the history did not open"
sleep 0.5
"$ROOT/tools/vm" click "$right" "$top"
wait_for true "$dnd" || fail "do not disturb: a click on the switch did not turn it on"
key tab
key spc
wait_for false "$dnd" || fail "do not disturb: Tab then Space did not turn it off"
pass "do not disturb: the switch turns by click and by keyboard"

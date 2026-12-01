#!/bin/bash
# The bar: notifications land in the history (do not disturb keeps them off the island), typing
# on the hovered field opens the launcher, a click on the status capsule opens the control panel
# and a click elsewhere closes it.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

mode='fuze-shell ipc call island mode'
control='fuze-shell ipc call island control'
count='fuze-shell ipc call notifications count'
cleanup() { vm 'fuze config reset notifications.timeout; fuze config reset notifications.do_not_disturb' || true; }
trap cleanup EXIT

vm 'fuze-shell ipc call launcher close; fuze config set notifications.timeout 1'
wait_for idle "$mode" || fail "bar: island not resting at start"

before=$(vm "$count")
vm 'notify-send "Bar test" "kept"'
wait_for notification "$mode" || fail "bar: a notification did not show"
wait_for idle "$mode" 30 || fail "bar: the notification did not leave the island"
wait_for $(( before + 1 )) "$count" || fail "bar: the notification is not in the history"
vm 'fuze-shell ipc call notifications toggle'
wait_for center "$mode" || fail "bar: the history did not open"
vm 'fuze-shell ipc call notifications toggle'
wait_for idle "$mode" || fail "bar: the history did not close"

vm 'fuze config set notifications.do_not_disturb true'
vm 'notify-send "Bar test" "held back"'
wait_for $(( before + 2 )) "$count" || fail "bar: do not disturb lost the notification"
[[ $(vm "$mode") == idle ]] || fail "bar: do not disturb let a notification onto the island"
vm 'fuze config reset notifications.do_not_disturb'

read -r x y width height < <(vm "hyprctl monitors -j | jq -r '.[] | select(.focused) | \"\(.x) \(.y) \((.width / .scale) | floor) \((.height / .scale) | floor)\"'")
margin=$(vm 'fuze config get theme.window.gap_outer')
line=$(( y + margin + $(vm 'fuze config get theme.island.height') / 2 ))

# The pointer on the field gives it the keyboard: typing opens the launcher, no click needed.
"$ROOT/tools/vm" click $(( x + width / 2 - 60 )) "$line"
sleep 0.5
key g
wait_for launcher "$mode" || fail "bar: typing on the hovered field did not open the launcher"
key esc
wait_for idle "$mode" || fail "bar: Escape did not close the launcher"

"$ROOT/tools/vm" click $(( x + width - margin - 20 )) "$line"
wait_for true "$control" || fail "bar: a click on the status capsule did not open the control panel"
"$ROOT/tools/vm" click $(( x + width / 2 )) $(( y + height / 2 ))
wait_for false "$control" || fail "bar: a click elsewhere did not close the control panel"
pass "bar: history, do not disturb, launcher and control panel"

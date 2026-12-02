#!/bin/bash
# The bar: notifications land in the history (do not disturb keeps them off the island), a click
# on the island opens its panel, typing there searches, and a click elsewhere closes it.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

mode='fuze-shell ipc call island mode'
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
line=$(( y + $(vm 'fuze config get theme.island.height') / 2 ))

"$ROOT/tools/vm" click $(( x + width / 2 )) "$line"
wait_for home "$mode" || fail "bar: a click on the island did not open its panel"
key g
wait_for launcher "$mode" || fail "bar: typing in the panel did not search"
key esc
wait_for idle "$mode" || fail "bar: Escape did not close the search"

"$ROOT/tools/vm" click $(( x + width / 2 )) "$line"
wait_for home "$mode" || fail "bar: the panel did not open a second time"
"$ROOT/tools/vm" click $(( x + width / 2 )) $(( y + height / 2 ))
wait_for idle "$mode" || fail "bar: a click elsewhere did not close the panel"
pass "bar: history, do not disturb, panel and search"

#!/bin/bash
# Rapid pointer reversals must keep the field and status responsive, including their margins.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

mode='fuze-shell ipc call island mode'
control='fuze-shell ipc call island control'
vm 'fuze-shell ipc call launcher close'
read -r x y width height < <(vm "hyprctl monitors -j | jq -r '.[] | select(.focused) | \"\(.x) \(.y) \((.width / .scale) | floor) \((.height / .scale) | floor)\"'")
margin=$(vm 'fuze config get theme.window.gap_outer')
reach=$(vm 'fuze config get theme.island.hover_margin')
line=$(( y + margin - reach / 2 ))
field=$(( x + width / 2 - 60 ))
status=$(( x + width - margin - 30 ))

sweep() {
  local i stops=()
  for (( i=0; i<40; i++ )); do
    stops+=("$1 $line 30" "$(( x + width / 2 )) $(( y + height / 2 )) 30")
  done
  "$ROOT/tools/vm" path "${stops[@]}"
}

sweep "$field"
"$ROOT/tools/vm" move "$field" "$line"
key g
wait_for launcher "$mode" || fail "bar hover: the field stopped taking typing after rapid reversals"
key esc
"$ROOT/tools/vm" move $(( x + width / 2 )) $(( y + height / 2 ))
wait_for idle "$mode" || fail "bar hover: launcher stayed open"

line=$(( y + margin - reach / 2 ))
sweep "$status"
"$ROOT/tools/vm" move "$status" "$line"
wait_for false "$control" || fail "bar hover: hovering opened the status menu"
line=$(( y + margin + $(vm 'fuze config get theme.island.height') / 2 ))
"$ROOT/tools/vm" click "$status" "$line"
wait_for true "$control" || fail "bar hover: click did not open the status menu"
"$ROOT/tools/vm" move $(( x + width / 2 )) $(( y + height / 2 ))
wait_for true "$control" || fail "bar hover: leaving closed a menu opened by click"
"$ROOT/tools/vm" click "$status" "$line"
wait_for false "$control" || fail "bar hover: second click did not close the menu"
"$ROOT/tools/vm" click "$status" "$line"
wait_for true "$control" || fail "bar hover: menu could not reopen"
"$ROOT/tools/vm" click $(( x + width / 2 )) $(( y + height / 2 ))
wait_for false "$control" || fail "bar hover: outside click did not close the menu"
pass "bar hover: 160 rapid crossings, padded reach, typing and click-only status menu"

#!/bin/bash
# Every simple rotation keeps relative pointer directions and the hit target consistent.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

screen=$(vm 'fuze displays list | jq -r ".[0].key"')
existing=$(addresses be.fuze.Settings)
cleanup() {
  input_stop
  close_new be.fuze.Settings "$existing"
  vm "fuze displays reset '$screen'" || true
}
trap cleanup EXIT
input_start pointer
vm "fuze displays set '$screen' --mode 1920x1080@60.00 --scale 1"
control='fuze-shell ipc call island control'
margin=$(vm 'fuze config get theme.window.gap_outer')
line=$(( margin + $(vm 'fuze config get theme.island.height') / 2 ))

for rotation in 0 90 180 270; do
  vm "fuze displays set '$screen' --rotation $rotation"
  wait_for "$(( rotation / 90 ))" 'hyprctl monitors -j | jq ".[0].transform"' || fail "rotation: $rotation did not apply"
  read -r width height < <(vm 'fuze displays list | jq -r ".[0] | \"\(.width) \(.height)\""')
  if (( rotation == 90 || rotation == 270 )); then
    [[ $width == 1080 && $height == 1920 ]] || fail "rotation: portrait geometry is wrong"
  else
    [[ $width == 1920 && $height == 1080 ]] || fail "rotation: landscape geometry is wrong"
  fi
  for move in '60 0 x >' '-60 0 x <' '0 60 y >' '0 -60 y <'; do
    read -r dx dy axis comparison <<< "$move"
    vm 'hyprctl dispatch "hl.dsp.cursor.move({ x = 240, y = 240 })" >/dev/null'
    wait_for true 'hyprctl cursorpos -j | jq ".x == 240 and .y == 240"' || fail "rotation: could not place the pointer"
    input_send "$dx $dy"
    wait_for true "hyprctl cursorpos -j | jq '.$axis $comparison 240'" || fail "rotation: $rotation inverted $axis movement"
  done
  # The real relative pointer clicks the shell at its reported position, without a tablet mapping.
  vm "hyprctl dispatch 'hl.dsp.cursor.move({ x = $(( width - margin - 20 )), y = $line })' >/dev/null"
  input_send '1 0'
  input_send click
  wait_for true "$control" || fail "rotation: $rotation missed the status capsule"
  vm 'hyprctl dispatch "hl.dsp.cursor.move({ x = 240, y = 240 })" >/dev/null'
  input_send '1 0'
  input_send click
  wait_for false "$control" || fail "rotation: $rotation missed the desktop"
  "$ROOT/tools/vm" move 240 240
  wait_for true 'hyprctl cursorpos -j | jq "(.x - 240 | fabs) < 2 and (.y - 240 | fabs) < 2"' || fail "rotation: $rotation misplaced the tablet pointer"
  "$ROOT/tools/vm" move 240 300
  wait_for true 'hyprctl cursorpos -j | jq "(.y - 300 | fabs) < 2"' || fail "rotation: $rotation inverted the tablet pointer"
  "$ROOT/tools/vm" click $(( width - margin - 20 )) "$line"
  wait_for true "$control" || fail "rotation: $rotation misplaced the tablet click"
  "$ROOT/tools/vm" click 240 240
  wait_for false "$control" || fail "rotation: $rotation misplaced the tablet desktop click"
  "$ROOT/tools/vm" shot "$ROOT/build/rotation-$rotation.png" >/dev/null
done
if vm "fuze displays set '$screen' --rotation 6 2>/dev/null"; then
  fail "rotation: a reflection was accepted as a rotation"
fi
vm "fuze displays set '$screen' --rotation 0; hyprctl dispatch 'hl.dsp.exec_cmd(\"uwsm app -- fuze-settings displays\")' >/dev/null"
wait_for 1 "$(count_of be.fuze.Settings)" || fail "rotation: Settings did not open"
read -r x y width < <(vm 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.Settings\") | \"\(.at[0]) \(.at[1]) \(.size[0])\""')
"$ROOT/tools/vm" click $(( x + width - 95 )) $(( y + 315 ))
key down
key down
key ret
wait_for 2 'hyprctl monitors -j | jq ".[0].transform"' || fail "rotation: the Settings row did not apply 180 degrees"
[[ $(vm 'fuze displays list | jq ".[0].rotation"') == 180 ]] || fail "rotation: Settings did not save degrees"
"$ROOT/tools/vm" shot "$ROOT/build/settings-rotation-180.png" >/dev/null
pass "rotation: four orientations, pointer directions, click targets and the Settings row"

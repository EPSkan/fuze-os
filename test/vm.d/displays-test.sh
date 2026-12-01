#!/bin/bash
# A screen rule applies live: mode and scale change, a blurry scale is refused, reset goes back,
# and screens arrange one above the other.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

screen=$(vm 'fuze displays list | jq -r ".[0].key"')
# Start from no rule, the state reset returns to.
vm "fuze displays reset '$screen'"
sleep 1
before=$(vm 'hyprctl monitors -j | jq -r ".[0] | \"\(.width)x\(.height)\""')
# The second part adds a virtual screen: take it away too.
cleanup() { vm "fuze displays reset '$screen'; fuze displays reset FUZE-TEST; hyprctl output remove FUZE-TEST; hyprctl output remove FUZE-SCALE" >/dev/null 2>&1 || true; }
trap cleanup EXIT

state="hyprctl monitors -j | jq -r '.[0] | \"\\(.width)x\\(.height) \\(.scale)\"'"
vm "fuze displays set '$screen' --mode 1920x1080@60.00 --scale 1.25"
wait_for "1920x1080 1.25" "$state" || fail "displays: mode and scale did not apply"
if vm "fuze displays set '$screen' --scale 1.75 2>/dev/null"; then
  fail "displays: a scale that blurs 1920x1080 was accepted"
fi
vm "fuze displays reset '$screen'"
wait_for "$before" "hyprctl monitors -j | jq -r '.[0] | \"\\(.width)x\\(.height)\"'" || fail "displays: reset did not restore the screen"
pass "displays: rules apply live, blurry scales refused, reset restores"

# Arrangement, with a virtual second screen: placing it above moves the real one below it.
vm 'hyprctl output create headless FUZE-TEST >/dev/null'
height=$(vm "fuze displays list | jq '.[] | select(.name == \"FUZE-TEST\") | .height'")
vm "fuze displays arrange '$screen=0,0' 'FUZE-TEST=0,-$height'"
places="hyprctl monitors -j | jq -c '[.[] | {name, x, y}] | sort_by(.name)'"
wait_for "[{\"name\":\"FUZE-TEST\",\"x\":0,\"y\":0},{\"name\":\"Virtual-1\",\"x\":0,\"y\":$height}]" "$places" \
  || fail "displays: the arrangement did not apply"
pass "displays: screens arranged one above the other"

# Mirroring: the virtual screen shows the real one and the shell leaves it, then gets it back.
mirrored="hyprctl monitors all -j | jq -r '.[] | select(.name == \"FUZE-TEST\") | .mirrorOf'"
shell_on_it="hyprctl layers -j | jq 'has(\"FUZE-TEST\")'"
if vm "fuze displays set FUZE-TEST --mirror FUZE-TEST 2>/dev/null"; then
  fail "displays: a screen was made to mirror itself"
fi
vm "fuze displays set FUZE-TEST --mirror '$screen'"
wait_for "$(vm 'hyprctl monitors -j | jq ".[] | select(.name == \"Virtual-1\") | .id"')" "$mirrored" \
  || fail "displays: the screen does not mirror"
wait_for false "$shell_on_it" || fail "displays: the shell stays on a mirrored screen"
vm "fuze displays set FUZE-TEST --mirror none"
wait_for none "$mirrored" || fail "displays: the mirror did not stop"
wait_for true "$shell_on_it" || fail "displays: the shell did not come back to the screen"
pass "displays: a screen mirrors another, without its own shell"

# Headless outputs have no EDID: resolution changes must stay readable without storing a rule.
vm 'hyprctl output create headless FUZE-SCALE >/dev/null'
automatic="hyprctl monitors -j | jq -r '.[] | select(.name == \"FUZE-SCALE\") | \"\\(.width)x\\(.height) \\(.scale) \\(.transform)\"'"
wait_for '1920x1080 1 0' "$automatic" \
  || fail "displays: a 1080p screen without a size is not at scale 1"
rules=$(vm 'fuze config get displays.monitors')
for mode in 2560x1440 3840x2160 3840x2400 5120x2880 6016x3384; do
  scale=$(vm "fuze displays density '$mode' 0x0")
  for transform in 0 1; do
    vm "hyprctl dispatch 'function() hl.monitor({ output = \"FUZE-SCALE\", mode = \"$mode@30\", scale = 1, transform = $transform }) end' >/dev/null"
    actual="hyprctl monitors -j | jq 'any(.[]; .name == \"FUZE-SCALE\" and .width == ${mode%x*} and .height == ${mode#*x} and ((.scale - $scale) | fabs) < 0.005 and .transform == $transform and ((.refreshRate - 30) | fabs) < 0.01)'"
    wait_for true "$actual" || fail "displays: automatic scale did not settle for $mode, transform $transform"
  done
done
[[ $(vm 'fuze config get displays.monitors') == "$rules" ]] || fail "displays: automatic scaling wrote user settings"
host='{"scale":2,"arrange":[{"name":"FUZE-SCALE","x":0,"y":1080,"width":3840,"height":2400,"refresh":30}]}'
vm "printf '%s\\n' '$host' | timeout 2 fuze displays link >/dev/null" || [[ $? == 124 ]]
wait_for '3840x2400 2 0' "$automatic" || fail "displays: the Mac scale did not settle"
[[ $(vm 'fuze config get displays.monitors') == "$rules" ]] || fail "displays: the Mac scale wrote user settings"
vm 'fuze displays set FUZE-SCALE --mode 1920x1080@60.00 --rotation 90'
wait_for '1920x1080 1 1' "$automatic" || fail "displays: a mode and rotation rule disabled automatic scaling"
vm 'hyprctl reload >/dev/null'
wait_for '1920x1080 1 1' "$automatic" || fail "displays: reloading lost the automatic scale of a partial rule"
vm 'fuze displays set FUZE-SCALE --scale 1.25'
vm "printf '%s\\n' '$host' | timeout 2 fuze displays link >/dev/null" || [[ $? == 124 ]]
wait_for '1920x1080 1.25 1' "$automatic" || fail "displays: the Mac overrode the saved scale, mode or rotation"
vm 'fuze displays reset FUZE-SCALE'
vm 'hyprctl output remove FUZE-SCALE >/dev/null'
pass "displays: a screen without a rule gets the scale of its size"
# A dock may disappear and return repeatedly: rules belong to the saved screen, not its runtime id.
vm 'fuze displays set FUZE-TEST --mode 1920x1080@60.00 --scale 1.25 --rotation 90'
state="hyprctl monitors -j | jq -c '.[] | select(.name == \"FUZE-TEST\") | {width, height, scale, transform, x, y}'"
wait_for 1 'hyprctl monitors -j | jq ".[] | select(.name == \"FUZE-TEST\") | .transform"' || fail "displays: the dock rotation did not apply"
expected=$(vm "$state")
saved=$(vm 'fuze config get displays.monitors | jq -c ".[] | select(.name == \"FUZE-TEST\")"')
for attempt in 1 2 3; do
  vm 'hyprctl output remove FUZE-TEST >/dev/null'
  wait_for false 'hyprctl monitors -j | jq "any(.[]; .name == \"FUZE-TEST\")"' || fail "displays: the dock did not disconnect"
  [[ $(vm 'fuze config get displays.monitors | jq -c ".[] | select(.name == \"FUZE-TEST\")"') == "$saved" ]] \
    || fail "displays: unplugging erased the saved settings"
  vm 'hyprctl reload >/dev/null; hyprctl output create headless FUZE-TEST >/dev/null'
  wait_for "$expected" "$state" || fail "displays: dock reconnect $attempt lost its settings"
  [[ $(vm 'fuze displays list | jq -c ".[] | select(.name == \"FUZE-TEST\") | [.scale, .rotation, .width, .height]"') == '[1.25,90,864,1536]' ]] \
    || fail "displays: the reconnected settings disagree with the compositor"
done
pass "displays: mode, scale, rotation and arrangement survive three dock reconnects"

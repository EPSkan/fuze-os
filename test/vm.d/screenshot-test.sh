#!/bin/bash
# The area screenshot shortcut pressed again while picking cancels the selection, instead of
# stacking one more layer over the screen at each press.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

pickers='pgrep -cx slurp || true'
vm 'pkill -x slurp' || true
key meta_l shift c
wait_for 1 "$pickers" || fail "screenshot: Super+Shift+C did not start picking an area"
key meta_l shift c
wait_for 0 "$pickers" || fail "screenshot: Super+Shift+C again did not cancel the selection"
for _ in 1 2 3 4 5 6; do key meta_l shift c; done
sleep 1
(( $(vm "$pickers") <= 1 )) || fail "screenshot: repeated presses stacked selection layers"
vm 'pkill -x slurp' || true
pass "screenshot: the area shortcut toggles picking, repeated presses never stack"

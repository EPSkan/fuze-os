#!/bin/bash
# The Settings app opens as a normal app window, and launching it again brings that window back.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

count=$(count_of be.fuze.Settings)
launch='hyprctl dispatch "hl.dsp.exec_cmd(\"uwsm app -- be.fuze.Settings.desktop\")" >/dev/null'
vm 'pkill -x fuze-settings' || true
wait_for 0 "$count" || fail "settings app: could not start from no window"
vm "hyprctl dispatch 'hl.dsp.focus({ workspace = 4 })' >/dev/null; $launch"
wait_for 1 "$count" 60 || fail "settings app: no window"
vm "$launch"
sleep 2
[[ $(vm "$count") == 1 ]] || fail "settings app: a second launch opened a second window"
vm 'pkill -x fuze-settings' || true
pass "settings app: one window, brought back by a second launch"

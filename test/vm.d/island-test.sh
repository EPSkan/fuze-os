#!/bin/bash
# The island turns into a notification, a volume level and a password prompt, then rests again.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

mode='fuze-shell ipc call island mode'
cleanup() { vm 'fuze config reset notifications.timeout; sudo rm -f /tmp/island-polkit' || true; }
trap cleanup EXIT

vm 'systemctl --user restart fuze-shell'
wait_for idle "$mode" || fail "island: not resting at start"
vm 'fuze config set notifications.timeout 2'

vm 'notify-send "Island test" "hello"'
wait_for notification "$mode" || fail "island: a notification did not show"
wait_for idle "$mode" 30 || fail "island: the notification did not expire"

if vm 'wpctl inspect @DEFAULT_AUDIO_SINK@ >/dev/null 2>&1'; then
  # A level equal to the current one changes nothing: alternate between two. Expanded in the VM.
  # shellcheck disable=SC2016
  vm 'current=$(wpctl get-volume @DEFAULT_AUDIO_SINK@ | cut -d" " -f2); [[ $current == 0.30 ]] && next=0.6 || next=0.3; wpctl set-volume @DEFAULT_AUDIO_SINK@ $next'
  wait_for osd "$mode" || fail "island: a volume change did not show"
  wait_for idle "$mode" || fail "island: the volume level did not go away"
else
  skip "island: no audio output in this VM, volume level not checked"
fi

vm 'echo "dev:dev" | sudo chpasswd; hyprctl dispatch "hl.dsp.exec_cmd(\"pkexec touch /tmp/island-polkit\")" >/dev/null'
wait_for polkit "$mode" || fail "island: the password prompt did not show"
# The prompt is up before its field holds the keyboard: keys sent at once can be lost.
sleep 0.5
type_password d e v
wait_for idle "$mode" || fail "island: the prompt stayed after the right password"
vm 'test -f /tmp/island-polkit' || fail "island: the authorised action did not run"
pass "island: notification, volume level and password prompt"

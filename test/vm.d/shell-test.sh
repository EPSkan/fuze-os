#!/bin/bash
# The shell runs as a user service, puts one island on every screen (hotplug included) without a
# TypeError in its journal, and the launcher opens from its shortcut, filters as you type and
# launches with Return.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

# What the shell logged since it started, with the session.
# shellcheck disable=SC2016
type_errors='journalctl --user -u fuze-shell _SYSTEMD_INVOCATION_ID=$(systemctl --user show -p InvocationID --value fuze-shell) -o cat | grep TypeError || true'
bars="hyprctl layers -j | jq '[.[] | .levels[] | .[] | select(.namespace == \"fuze-bar\")] | length'"

cleanup() { vm 'hyprctl output remove FUZE-TEST >/dev/null 2>&1' || true; }
trap cleanup EXIT

vm 'systemctl --user is-active --quiet fuze-shell' || fail "shell: fuze-shell.service is not running"
screens=$(vm 'hyprctl monitors -j | jq length')
wait_for "$screens" "$bars" || fail "shell: not one bar per screen"

vm 'hyprctl output create headless FUZE-TEST >/dev/null'
wait_for $((screens + 1)) "$bars" || fail "shell: no bar on a screen plugged in"
vm 'hyprctl output remove FUZE-TEST >/dev/null'
wait_for "$screens" "$bars" || fail "shell: bar left behind on an unplugged screen"
errors=$(vm "$type_errors")
[[ -z $errors ]] || fail "shell: TypeError in its journal" "$errors"

vm 'fuze-shell ipc call launcher close; hyprctl dispatch "hl.dsp.focus({ workspace = 8 })" >/dev/null'
existing=$(addresses com.mitchellh.ghostty)
key meta_l ret
wait_for home 'fuze-shell ipc call island mode' || fail "shell: the launcher shortcut did not open the island"
key g
key h
key ret
wait_for com.mitchellh.ghostty 'hyprctl activewindow -j | jq -r .class' 60 || fail "shell: typing 'gh' and Return did not activate Ghostty"
wait_for idle 'fuze-shell ipc call island mode' || fail "shell: launching left the launcher open"
close_new com.mitchellh.ghostty "$existing"
pass "shell: bars follow screens without a TypeError, launcher searches and launches"

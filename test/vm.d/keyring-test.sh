#!/bin/bash
# Logging in through the login screen opens the login keyring with the same password, and Brave
# keeps its secrets there, never in its fixed-key "basic" store.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

# shellcheck disable=SC2016
card_up='sudo -u greeter env XDG_RUNTIME_DIR=/run/user/$(id -u greeter) HYPRLAND_INSTANCE_SIGNATURE=$(sudo ls -t /run/user/$(id -u greeter)/hypr | head -n1) hyprctl layers -j | jq "[.[] | .levels[] | .[] | select(.namespace == \"fuze-greeter\")] | length"'
# Stored and read back without a prompt: the login keyring is open. A locked one would ask, and wait.
open_keyring='echo -n ok | timeout 5 secret-tool store --label=fuze-test fuze test && secret-tool lookup fuze test; secret-tool clear fuze test'

vm 'echo "dev:dev" | sudo chpasswd; sudo faillock --user dev --reset'
# A real logout ends the user's manager and its keyring daemon; SSH would keep them alive.
vm 'sudo loginctl terminate-user dev' >/dev/null 2>&1 || true
wait_for 1 "$card_up" 90 || fail "keyring: no login screen after logging out"
sleep 2
type_password d e v
wait_for active 'systemctl --user is-active fuze-shell' 90 || fail "keyring: the password did not open the desktop"
# A login-only daemon expires after 120 seconds if no app initializes it. The first client
# must still find the unlocked keyring after that deadline.
sleep 125
wait_for ok "$open_keyring" || fail "keyring: the login keyring is locked after login"

before=$(addresses brave-browser)
vm "hyprctl dispatch 'hl.dsp.exec_cmd(\"uwsm app -- brave\")' >/dev/null"
wait_for 1 'secret-tool search --all application brave 2>/dev/null | grep -c "^label = Brave Safe Storage$"' 60 ||
  fail "keyring: Brave keeps no key in the login keyring"
close_new brave-browser "$before"
pass "keyring: open at login with the password, Brave's key inside"

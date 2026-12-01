#!/bin/bash
# Logging out lands on the Fuze login screen. A wrong password brings the card back with a
# message; the right one opens the desktop.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

# Ask the greeter's own Hyprland whether the card's layer is mapped: after a cold boot it takes
# several seconds, and keys sent before that are lost. Expanded in the VM.
# shellcheck disable=SC2016
card_up='sudo -u greeter env XDG_RUNTIME_DIR=/run/user/$(id -u greeter) HYPRLAND_INSTANCE_SIGNATURE=$(sudo ls -t /run/user/$(id -u greeter)/hypr | head -n1) hyprctl layers -j | jq "[.[] | .levels[] | .[] | select(.namespace == \"fuze-greeter\")] | length"'
# shellcheck disable=SC2016
retried='sudo cat /proc/$(pgrep -u greeter -x qs)/environ 2>/dev/null | tr "\0" "\n" | grep -c "^FUZE_GREETER_RETRY=1$" || true'

# Earlier failed attempts may have locked the account (install/faillock.sh): start unlocked.
vm 'echo "dev:dev" | sudo chpasswd; sudo faillock --user dev --reset'
radio=$(vm 'systemctl is-active bluetooth' || true)
vm 'uwsm stop >/dev/null 2>&1' || true
wait_for 1 "$card_up" 90 || fail "greeter: no login screen after logging out"
[[ $(vm 'systemctl show greetd -p After --value') == *bluetooth.service* ]] \
  || fail "greeter: Bluetooth is not ordered before login"
if [[ $radio == active ]]; then
  wait_for active 'systemctl is-active fuze-bluetooth-reconnect' || fail "greeter: Bluetooth reconnection depended on the user's session"
fi
sleep 1
# The console behind it stays empty: anything printed there (Hyprland's logo, a log line) shows
# for a moment before the login screen draws and after it quits.
[[ -z $(vm 'sudo cat /dev/vcs1 | tr -d " \n"') ]] || fail "greeter: text left on the console behind the login screen"

type_password x
wait_for 1 "$retried" 60 || fail "greeter: a wrong password did not bring the card back"
wait_for 1 "$card_up" 60 || fail "greeter: the card did not show again after a wrong password"
sleep 2

# Keys injected through QEMU right after a cold boot are sometimes dropped, which a person typing
# after seeing the card never hits. Up to three tries: a real failure fails all three.
for attempt in 1 2 3; do
  type_password d e v
  wait_for 1 'pgrep -u dev -c -x Hyprland || true' 30 && break
  (( attempt < 3 )) || fail "greeter: the password did not open the desktop"
  wait_for 1 "$card_up" 60 || fail "greeter: the card did not come back after a failed try"
  sleep 2
done
wait_for 0 'pgrep -u greeter -c -x Hyprland || true' 60 || fail "greeter: the login screen stayed after login"
wait_for active 'systemctl --user is-active fuze-shell' 60 || fail "greeter: the shell did not start in the new session"
pass "greeter: empty console behind it, wrong password retried with a message, right one opens the desktop"

trap "vm 'echo dev:dev | sudo chpasswd'" EXIT
wait_for active 'systemctl --user is-active graphical-session.target' 60 || fail "greeter: desktop session did not finish starting"
vm 'sudo passwd --delete dev >/dev/null'
vm 'uwsm stop' || true
wait_for 1 "$card_up" 90 || fail "greeter: no login screen for a passwordless account"
sleep 1
key ret
wait_for 1 'pgrep -u dev -c -x Hyprland || true' 60 || fail "greeter: Enter did not log in a passwordless account"
wait_for active 'systemctl --user is-active fuze-shell' 60 || fail "greeter: no desktop for a passwordless account"
pass "greeter: passwordless accounts log in with Enter"

#!/bin/bash
# Changing your own password takes the login keyring along: after logging in again with the new
# password, the keyring is open. Puts the password back the same way at the end.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

# shellcheck disable=SC2016
card_up='sudo -u greeter env XDG_RUNTIME_DIR=/run/user/$(id -u greeter) HYPRLAND_INSTANCE_SIGNATURE=$(sudo ls -t /run/user/$(id -u greeter)/hypr | head -n1) hyprctl layers -j | jq "[.[] | .levels[] | .[] | select(.namespace == \"fuze-greeter\")] | length"'
open_keyring='echo -n ok | timeout 5 secret-tool store --label=fuze-test fuze test && secret-tool lookup fuze test; secret-tool clear fuze test'
scratch=$(vm 'mktemp -d')
changed=false
cleanup() {
  local restored=true
  if [[ $changed == true ]]; then
    change_password devx dev || restored=false
  fi
  vm "rm -rf '$scratch'"
  [[ $restored == true ]] || fail "password: the account and keyring could not be restored together"
}
trap cleanup EXIT

change_password() {
  local current=$1 next=$2 letter
  wait_for idle 'fuze-shell ipc call island mode' || return 1
  vm "printf '%s\\n' '$current' '$next' > '$scratch/input'
rm -f '$scratch/status'
cat > '$scratch/change' <<'SH'
#!/bin/bash
set -euo pipefail
status=0
fuze users password dev < '$scratch/input' > '$scratch/log' 2>&1 || status=\$?
echo \$status > '$scratch/status'
SH
hyprctl dispatch \"hl.dsp.exec_cmd(\\\"bash '$scratch/change'\\\")\" >/dev/null"
  # An authorization granted earlier can complete without another prompt.
  wait_for true "if [[ -f '$scratch/status' ]] || [[ \$(fuze-shell ipc call island mode) == polkit ]]; then echo true; fi" || return 1
  if [[ $(vm 'fuze-shell ipc call island mode') == polkit ]]; then
    sleep 0.5
    for (( letter = 0; letter < ${#current}; letter++ )); do key "${current:letter:1}"; done
    key ret
  fi
  wait_for 0 "cat '$scratch/status' 2>/dev/null" || { vm "cat '$scratch/log'"; return 1; }
}

# Log out for real (SSH would keep the user's manager and keyring daemon alive), log in with $@.
login() {
  vm 'sudo loginctl terminate-user dev' >/dev/null 2>&1 || true
  wait_for 1 "$card_up" 90 || fail "password: no login screen after logging out"
  sleep 2
  type_password "$@"
  wait_for active 'systemctl --user is-active fuze-shell' 90 || fail "password: '$*' did not open the desktop"
}

vm 'echo "dev:dev" | sudo chpasswd; sudo faillock --user dev --reset'
login d e v
wait_for ok "$open_keyring" || fail "password: the keyring is not open to start with"
change_password dev devx || fail "password: fuze users password failed"
changed=true
login d e v x
wait_for ok "$open_keyring" || fail "password: the keyring did not follow the new password"
change_password devx dev || fail "password: restoring the account and keyring failed"
changed=false
login d e v
wait_for ok "$open_keyring" || fail "password: the restored keyring is locked"
pass "password: the login keyring follows a changed password"

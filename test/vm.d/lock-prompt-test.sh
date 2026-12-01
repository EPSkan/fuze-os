#!/bin/bash
# A wrong password on the lock screen says so, never with PAM's own question ("Password: ").
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

trap "vm 'echo dev:dev | sudo chpasswd; sudo faillock --user dev --reset'" EXIT

locked='fuze-shell ipc call lock isLocked'

vm 'echo "dev:dev" | sudo chpasswd; sudo faillock --user dev --reset'
wait_for false "$locked" || fail "lock prompt: already locked at start"
key meta_l l
wait_for true "$locked" || fail "lock prompt: Super+L did not lock"
first=$(vm 'hyprctl monitors -j | jq -r ".[] | select(.focused) | .name"')
wait_for "$first" 'fuze-shell ipc call lock focusedOutput' || fail "lock prompt: the password field is not ready"
type_password x
sleep 3
status=$(vm 'fuze-shell ipc call lock status')
# PAM's prompt ends with a colon in every language, a refusal never does.
[[ -n $status && ! $status =~ :[[:space:]]*$ ]] || fail "lock prompt: a wrong password shows '$status'"
type_password d e v
wait_for false "$locked" 30 || fail "lock prompt: the right password did not unlock"
pass "lock prompt: a wrong password shows '$status', the right one unlocks"

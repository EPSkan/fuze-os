#!/bin/bash
# Super+L locks every screen; a wrong password keeps it locked, the right one unlocks.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

cleanup() { vm 'echo dev:dev | sudo chpasswd; hyprctl output remove FUZE-LOCK' >/dev/null 2>&1 || true; }
trap cleanup EXIT

locked='fuze-shell ipc call lock isLocked'

vm 'echo "dev:dev" | sudo chpasswd; sudo faillock --user dev --reset'
wait_for false "$locked" || fail "lock: already locked at start"
key meta_l l
wait_for true "$locked" || fail "lock: Super+L did not lock"
first=$(vm 'hyprctl monitors -j | jq -r ".[] | select(.focused) | .name"')
wait_for "$first" 'fuze-shell ipc call lock focusedOutput' || fail "lock: the password field is not ready"
type_password x
sleep 3
[[ $(vm "$locked") == true ]] || fail "lock: a wrong password unlocked"
type_password d e v
wait_for false "$locked" 30 || fail "lock: the right password did not unlock"

vm 'hyprctl output create headless FUZE-LOCK >/dev/null'
wait_for true 'hyprctl monitors -j | jq "any(.[]; .name == \"FUZE-LOCK\")"' || fail "lock: second screen did not appear"
bottom=$(vm 'fuze config get theme.lock.field_bottom')
field_height=$(vm 'fuze config get theme.island.height')
read -r first_x first_y second_x second_y < <(vm "hyprctl monitors -j | jq -r --argjson bottom '$bottom' --argjson field '$field_height' '[.[] | [.x + .width / .scale / 2, .y + .height / .scale * (1 - \$bottom) - \$field / 2] | map(floor)] | flatten | @tsv'")
key meta_l l
wait_for true "$locked" || fail "lock: multi-screen lock did not start"
wait_for "$first" 'fuze-shell ipc call lock focusedOutput' || fail "lock: the initial field is not ready"
"$ROOT/tools/vm" click "$second_x" "$second_y"
wait_for FUZE-LOCK 'fuze-shell ipc call lock focusedOutput' || fail "lock: the clicked external field is not ready"
key x
"$ROOT/tools/vm" click "$first_x" "$first_y"
wait_for "$first" 'fuze-shell ipc call lock focusedOutput' || fail "lock: the clicked first field is not ready"
key x
"$ROOT/tools/vm" click "$second_x" "$second_y"
wait_for FUZE-LOCK 'fuze-shell ipc call lock focusedOutput' || fail "lock: the external field did not regain focus"
type_password d e v
wait_for false "$locked" 30 || fail "lock: password stayed on the wrong screen or stale input survived a focus change"
pass "lock: wrong password refused, clicked screen receives typing and changing screens clears partial input"

vm 'hyprctl output remove FUZE-LOCK; sudo passwd --delete dev >/dev/null'
key meta_l l
wait_for true "$locked" || fail "lock: passwordless account did not lock"
wait_for "$first" 'fuze-shell ipc call lock focusedOutput' || fail "lock: passwordless field is not ready"
key ret
wait_for false "$locked" || fail "lock: Enter did not unlock a passwordless account"
pass "lock: passwordless accounts unlock with Enter"

#!/bin/bash
# The shell dying while the screen is locked never unlocks it: the restarted shell locks again,
# instead of Hyprland's "lockscreen app died" page. Idle locking follows the setting live.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

locked='fuze-shell ipc call lock isLocked 2>/dev/null || echo none'
unlock() {
  sleep 2
  type_password d e v
}
cleanup() { vm 'fuze config set idle.plugged.lock_after 0; fuze config set idle.plugged.screen_off_after 0' || true; }
trap cleanup EXIT

vm 'echo "dev:dev" | sudo chpasswd; sudo faillock --user dev --reset; fuze-shell ipc call lock lock'
wait_for true "$locked" || fail "lock recovery: could not lock"
vm 'systemctl --user kill --signal=KILL fuze-shell'
wait_for true "$locked" 60 || fail "lock recovery: the restarted shell did not lock again"
unlock
wait_for false "$locked" 30 || fail "lock recovery: could not unlock after the restart"

vm 'fuze config set idle.plugged.lock_after 1'
# A minute of waiting, whatever ssh costs per try: wait_for counts tries, not seconds.
sleep 55
wait_for true "$locked" 60 || fail "lock recovery: one idle minute did not lock"
unlock
wait_for false "$locked" 30 || fail "lock recovery: could not unlock after the idle lock"
pass "lock recovery: relocks after a crash, idle lock follows the setting live"

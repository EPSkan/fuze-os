#!/bin/bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
unset HYPRLAND_INSTANCE_SIGNATURE
migration_home=$probe
systemctl() {
  [[ $1 == --user ]] || return 1
  case $2 in
    daemon-reload) ;;
    enable) [[ $3 == --now && $4 == fuze-accounts.timer ]] || return 1
      mkdir -p "$migration_home/.config/systemd/user/timers.target.wants"
      ln -sf /usr/lib/systemd/user/fuze-accounts.timer "$migration_home/.config/systemd/user/timers.target.wants/fuze-accounts.timer" ;;
    *) return 1 ;;
  esac
}
for _attempt in 1 2; do source "$ROOT/migrations/1791385200.sh"; done
[[ -L $probe/.config/systemd/user/timers.target.wants/fuze-accounts.timer ]] || fail "accounts: timer not enabled"
! grep -q '^WakeSystem=true' "$ROOT/rootfs/usr/lib/systemd/user/fuze-accounts.timer" || fail "accounts: timer wakes the machine"
pass "accounts migration: idempotent, user timer, no wake"

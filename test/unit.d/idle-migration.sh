#!/bin/bash
# Idle delays set by hand before they split by power source keep their values on both sides.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo
build_fuze
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export HOME=$scratch XDG_CONFIG_HOME=$scratch/.config FUZE_PATH=$ROOT/rootfs/usr/share/fuze
export PATH=$CARGO_TARGET_DIR/debug:$PATH
unset HYPRLAND_INSTANCE_SIGNATURE
mkdir -p "$XDG_CONFIG_HOME/fuze"
cat > "$XDG_CONFIG_HOME/fuze/idle.toml" <<'TOML'
lock_after = 0
sleep_on_battery_after = 20
TOML
for _attempt in 1 2; do
  source "$ROOT/migrations/1791947307.sh" >/dev/null 2>&1
  for expected in battery.lock_after=0 plugged.lock_after=0 battery.sleep_after=20 \
    battery.screen_off_after=5 plugged.sleep_after=30; do
    [[ $(fuze config get "idle.${expected%=*}") == "${expected#*=}" ]] || fail "idle migration: idle.$expected expected"
  done
  for old in lock_after sleep_on_battery_after; do
    ! fuze config get "idle.$old" >/dev/null 2>&1 || fail "idle migration: idle.$old stayed"
  done
done
pass "idle migration: delays set by hand kept on battery and plugged in, run twice"

#!/bin/bash
# The session starts through greetd and uwsm, and the config loads without errors.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

[[ $(vm 'pgrep -c -x Hyprland') == 1 ]] || fail "session: Hyprland is not running"
errors=$(vm 'hyprctl configerrors')
[[ -z ${errors//[[:space:]]/} ]] || fail "session: config errors" "$errors"
vm 'systemctl --user is-active --quiet graphical-session.target' || fail "session: not managed by uwsm"
vm 'sudo -n true && test -w ~/.config' || fail "session: sudo or user configuration permissions are broken"
pass "session: Hyprland under uwsm, no config errors, system and user permissions work"

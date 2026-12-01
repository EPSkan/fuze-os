#!/bin/bash
# Theme and settings reach Hyprland, and a change applies live then reverts cleanly.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

expected=$(vm 'fuze config get theme.window.radius')
[[ $(option decoration:rounding int) == "$expected" ]] || fail "settings: theme radius not applied"

vm 'fuze config set theme.window.radius 23'
wait_for 23 'hyprctl getoption decoration:rounding -j | jq -r .int' || fail "settings: change not applied live"
vm 'fuze config reset theme.window.radius'
wait_for "$expected" 'hyprctl getoption decoration:rounding -j | jq -r .int' || fail "settings: reset not applied"
pass "settings: applied at start, changed and reset live"

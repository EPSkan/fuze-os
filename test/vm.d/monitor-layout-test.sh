#!/bin/bash
# Long-lived desktop surfaces follow an output when removing its neighbour shifts its origin.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

connector=$(vm 'hyprctl monitors -j | jq -r ".[0].name"')
cleanup() {
  vm 'hyprctl output remove FUZE-LAYOUT; hyprctl reload' >/dev/null 2>&1 || true
}
trap cleanup EXIT

vm 'hyprctl output create headless FUZE-LAYOUT >/dev/null'
vm "hyprctl eval 'hl.monitor({ output = \"$connector\", position = \"0x0\" }); hl.monitor({ output = \"FUZE-LAYOUT\", position = \"auto-right\" })' >/dev/null"
wait_for true 'hyprctl monitors -j | jq "any(.[]; .name == \"FUZE-LAYOUT\" and .x > 0)"' || fail "monitor-layout: the external output did not start to the right"
layers=$(cat <<'COMMAND'
jq -n --argjson monitors "$(hyprctl monitors -j)" --argjson layers "$(hyprctl layers -j)" '
  all($monitors[]; . as $monitor |
    [$layers[$monitor.name].levels[][] |
      select(.namespace == "fuze-wallpaper" or .namespace == "fuze-bar")] as $surfaces |
    ($surfaces | length) == 2 and all($surfaces[]; .x == $monitor.x and .y == $monitor.y))'
COMMAND
)
wait_for true "$layers" || fail "monitor-layout: desktop surfaces were not aligned initially"
vm "hyprctl eval 'hl.monitor({ output = \"$connector\", disabled = true })' >/dev/null"
wait_for 0 'hyprctl monitors -j | jq ".[] | select(.name == \"FUZE-LAYOUT\") | .x"' || fail "monitor-layout: the remaining output did not move to the origin"
wait_for true "$layers" || fail "monitor-layout: desktop surfaces kept their old position"
pass "monitor-layout: wallpaper and bar follow the remaining output without remapping"

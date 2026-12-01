#!/bin/bash
# A keyboard setting changed keeps the layout being typed on: Hyprland compiles the keymap again
# when one of its options changes, and would start over from the first layout.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

saved=$(vm 'cat ~/.config/fuze/input.toml 2>/dev/null' || true)
cleanup() {
  if [[ -n $saved ]]; then
    vm 'cat > ~/.config/fuze/input.toml' <<<"$saved"
  else
    vm 'rm -f ~/.config/fuze/input.toml'
  fi
  vm 'hyprctl reload >/dev/null'
}
trap cleanup EXIT

active="hyprctl devices -j | jq -r '.keyboards[] | select(.main) | .active_keymap'"
vm 'fuze config set input.keyboard.layout us,fr; fuze config set input.keyboard.variant ,'
vm 'hyprctl switchxkblayout all 1 >/dev/null'
wait_for French "$active" || fail "keyboard: could not switch to the second layout"
vm 'fuze config set input.keyboard.repeat_rate 30'
wait_for French "$active" 5 || fail "keyboard: a keyboard setting brought back the first layout"
pass "keyboard: a keyboard setting keeps the layout being typed on"

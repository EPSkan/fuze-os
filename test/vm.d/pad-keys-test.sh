#!/bin/bash
# The pad keys, pressed for real: Super+Q (A on AZERTY) opens and closes the pads, Super+number
# changes workspace and the pad stays open over it. A pad freed into the tiling carries a tag until
# its window goes back.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

cleanup() {
  # shellcheck disable=SC2016 # expanded in the VM
  vm 'special=$(hyprctl monitors -j | jq -r ".[] | select(.focused) | .specialWorkspace.name")
      case $special in
        special:keyone | special:keytwo) hyprctl dispatch "hl.dsp.workspace.toggle_special(\"${special#special:}\")" >/dev/null ;;
      esac
      for class in be.fuze.keyone be.fuze.keytwo; do
        hyprctl dispatch "hl.dsp.window.close({ window = \"class:^${class//./\\\\.}$\" })" >/dev/null 2>&1
      done
      rm -f ~/.config/fuze/scratchpads.toml ~/.local/share/applications/keyone.desktop ~/.local/share/applications/keytwo.desktop
      hyprctl reload >/dev/null' || true
}
trap cleanup EXIT

# shellcheck disable=SC2016 # expanded in the VM
vm 'mkdir -p ~/.local/share/applications ~/.config/fuze
for pad in keyone keytwo; do
  printf "[Desktop Entry]\nType=Application\nName=%s\nExec=env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.%s\n" $pad $pad > ~/.local/share/applications/$pad.desktop
  printf "[[pads]]\nname = \"%s\"\napp = \"%s\"\nclass = \"be.fuze.%s\"\n\n" $pad $pad $pad
done > ~/.config/fuze/scratchpads.toml
hyprctl reload >/dev/null'
wait_for true "hyprctl workspacerules -j | jq 'any(.[]; .workspaceString == \"special:keytwo\")'" \
  || fail "pad keys: the test pads were not loaded"

open_special="hyprctl monitors -j | jq -r '.[] | select(.focused) | .specialWorkspace.name'"
active="hyprctl monitors -j | jq -r '.[] | select(.focused) | .activeWorkspace.id'"

key meta_l 1
vm 'hyprctl eval "fuze.pads.toggle(\"keyone\")" >/dev/null'
wait_for special:keyone "$open_special" 40 || fail "pad keys: the first pad did not open"
wait_for 1 "hyprctl clients -j | jq '[.[] | select(.class == \"be.fuze.keyone\" and .workspace.name == \"special:keyone\")] | length'" 60 \
  || fail "pad keys: the first pad's window did not open"

vm 'hyprctl eval "fuze.pads.toggle(\"keytwo\")" >/dev/null'
wait_for special:keytwo "$open_special" 40 || fail "pad keys: the second pad did not open"
wait_for 1 "hyprctl clients -j | jq '[.[] | select(.class == \"be.fuze.keytwo\" and .workspace.name == \"special:keytwo\")] | length'" 60 \
  || fail "pad keys: the second pad's window did not open"

before=$(vm "$active")
key meta_l 2
wait_for true "[ \"\$($active)\" != $before ] && echo true" || fail "pad keys: Super+2 did not change workspace"
wait_for special:keytwo "$open_special" || fail "pad keys: the pad closed when the workspace changed"

key meta_l q
wait_for "" "$open_special" || fail "pad keys: Super+Q did not close the pad"
key meta_l q
wait_for special:keytwo "$open_special" || fail "pad keys: Super+Q did not reopen the last pad"

# A pad freed into the tiling leaves the island's row: the keys that walk the row skip it.
tags="hyprctl clients -j | jq -r '.[] | select(.class == \"be.fuze.keyone\") | .tags | index(\"fuze-freed:keyone\") != null'"
vm 'hyprctl dispatch "hl.dsp.focus({ window = \"class:^be\\\\.fuze\\\\.keyone$\" })" >/dev/null; hyprctl eval "fuze.pads.float_or_detach()" >/dev/null'
wait_for true "$tags" || fail "pad keys: the freed window carries no freed tag"
vm 'hyprctl dispatch "hl.dsp.focus({ window = \"class:^be\\\\.fuze\\\\.keyone$\" })" >/dev/null; hyprctl eval "fuze.pads.float_or_detach()" >/dev/null'
wait_for false "$tags" || fail "pad keys: the window sent back to its pad kept its freed tag"
pass "pad keys: Super+Q toggles, Super+number changes workspace, a freed pad is tagged"

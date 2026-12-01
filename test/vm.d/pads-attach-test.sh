#!/bin/bash
# Any window can become a pad, and a pad can be removed: the list follows, the window moves in.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

existing=$(addresses be.fuze.attachpad)
peers=$(addresses be.fuze.attachpeer)
cleanup() {
  close_new be.fuze.attachpad "$existing"
  close_new be.fuze.attachpeer "$peers"
  vm 'rm -f ~/.config/fuze/scratchpads.toml; hyprctl reload >/dev/null' || true
}
trap cleanup EXIT

names="fuze pads list | jq -r '[.[].name] | join(\",\")'"
before=$(vm "$names")
vm 'hyprctl dispatch "hl.dsp.focus({ workspace = 3 })" >/dev/null; hyprctl dispatch "hl.dsp.exec_cmd(\"env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.attachpeer\")" >/dev/null'
peer="hyprctl clients -j | jq -r '.[] | select(.class == \"be.fuze.attachpeer\") | \"\\(.workspace.name) \\(.floating)\"'"
wait_for '3 false' "$peer" 60 || fail "pads attach: the other window did not open"
vm 'hyprctl dispatch "hl.dsp.focus({ workspace = 3 })" >/dev/null; hyprctl dispatch "hl.dsp.exec_cmd(\"env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.attachpad\")" >/dev/null'
wait_for 1 "$(count_of be.fuze.attachpad)" 60 || fail "pads attach: test window did not open"
vm 'hyprctl dispatch "hl.dsp.focus({ window = \"class:^be\\\\.fuze\\\\.attachpad$\" })" >/dev/null; fuze pads attach'
wait_for "$before,attachpad" "$names" || fail "pads attach: the window's app was not added to the list"
wait_for "special:attachpad true" "hyprctl clients -j | jq -r '.[] | select(.class == \"be.fuze.attachpad\") | \"\\(.workspace.name) \\(.floating)\"'" \
  || fail "pads attach: the window did not move into its new pad"
wait_for '3 false' "$peer" || fail "pads attach: another window moved or floated"
vm 'fuze pads remove attachpad'
wait_for "$before" "$names" || fail "pads attach: remove did not drop the pad"
pass "pads attach: a window becomes a pad, and the pad can be removed"

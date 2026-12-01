#!/bin/bash
# A browser-like pad keeps only the window it launched: one opened from elsewhere stays on the desktop,
# and once freed, its shortcut returns to that window.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

existing=$(addresses be.fuze.multipad)
cleanup() {
  close_new be.fuze.multipad "$existing"
  vm 'rm -f ~/.config/fuze/scratchpads.toml ~/.local/share/applications/multipad.desktop; hyprctl reload >/dev/null' || true
}
trap cleanup EXIT

vm 'mkdir -p ~/.local/share/applications ~/.config/fuze
printf "[Desktop Entry]\nType=Application\nName=Multi pad test\nExec=env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.multipad\n" > ~/.local/share/applications/multipad.desktop
printf "[[pads]]\nname = \"multi\"\napp = \"multipad\"\nclass = \"be.fuze.multipad\"\nmulti = true\n" > ~/.config/fuze/scratchpads.toml
hyprctl reload >/dev/null'
wait_for true "hyprctl workspacerules -j | jq 'any(.[]; .workspaceString == \"special:multi\")'" \
  || fail "pads multi: the test pad was not loaded"

windows="hyprctl clients -j | jq -r '[.[] | select(.class == \"be.fuze.multipad\") | \"\\(.workspace.name) \\(.floating)\"] | sort | join(\",\")'"
vm 'hyprctl dispatch "hl.dsp.focus({ workspace = 3 })" >/dev/null; hyprctl dispatch "hl.dsp.exec_cmd(\"env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.multipad\")" >/dev/null'
wait_for "3 false" "$windows" 60 || fail "pads multi: a window opened from elsewhere went into the pad"
outside=$(addresses be.fuze.multipad)

vm 'hyprctl eval "fuze.pads.toggle(\"multi\")" >/dev/null'
wait_for "3 false,special:multi true" "$windows" 60 \
  || fail "pads multi: the pad did not launch its own window next to the one on the desktop"

vm 'hyprctl eval "fuze.pads.float_or_detach()" >/dev/null'
wait_for "3 false,3 false" "$windows" || fail "pads multi: detach did not move the pad window into the tiling"
freed=$(vm 'hyprctl activewindow -j | jq -r .address')
vm "hyprctl dispatch 'hl.dsp.focus({ window = \"address:$outside\" })' >/dev/null; hyprctl eval 'fuze.pads.toggle(\"multi\")' >/dev/null"
wait_for "$freed" "hyprctl activewindow -j | jq -r .address" || fail "pads multi: the shortcut did not go back to the freed window"
[[ $(vm "$windows") == "3 false,3 false" ]] || fail "pads multi: the shortcut launched another window"
pass "pads multi: the pad holds the window it launched, not one opened from elsewhere"

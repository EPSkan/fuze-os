#!/bin/bash
# A pad opens centered and floating, closes with toggle_last, detaches into the tiling and reattaches.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

# The test pad comes on top of the pads in use: a pad left out of the list frees its window into
# the tiling, where it stays for the tests that follow.
saved=$(vm 'cat ~/.config/fuze/scratchpads.toml 2>/dev/null' || true)
cleanup() {
  vm 'hyprctl dispatch "hl.dsp.window.close({ window = \"class:^be\\\\.fuze\\\\.padtest$\" })" >/dev/null 2>&1
      rm -f ~/.local/share/applications/padtest.desktop' || true
  if [[ -n $saved ]]; then
    vm 'cat > ~/.config/fuze/scratchpads.toml' <<<"$saved"
  else
    vm 'rm -f ~/.config/fuze/scratchpads.toml'
  fi
  vm 'hyprctl reload >/dev/null' || true
}
trap cleanup EXIT

# shellcheck disable=SC2016  # Expanded in the VM.
vm 'mkdir -p ~/.local/share/applications ~/.config/fuze
printf "[Desktop Entry]\nType=Application\nName=Pad test\nExec=env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.padtest\n" > ~/.local/share/applications/padtest.desktop
pads=$(cat ~/.config/fuze/scratchpads.toml 2>/dev/null || cat "$FUZE_PATH/config/scratchpads.toml")
printf "%s\n\n[[pads]]\nname = \"test\"\napp = \"padtest\"\nclass = \"be.fuze.padtest\"\n" "$pads" > ~/.config/fuze/scratchpads.toml
hyprctl reload >/dev/null'

pad_state="hyprctl clients -j | jq -r '.[] | select(.class == \"be.fuze.padtest\") | \"\\(.workspace.name) \\(.floating)\"'"
pad_tiled="hyprctl clients -j | jq -r '.[] | select(.class == \"be.fuze.padtest\") | \"\\(.workspace.name | startswith(\"special:\")) \\(.floating)\"'"
pad_width="hyprctl clients -j | jq -r '.[] | select(.class == \"be.fuze.padtest\") | .size[0]'"
open_special="hyprctl monitors -j | jq -r '.[0].specialWorkspace.name'"

# The reload is asynchronous: wait until the test pad's rule exists before using it.
wait_for true "hyprctl workspacerules -j | jq 'any(.[]; .workspaceString == \"special:test\")'" \
  || fail "scratchpads: the test pad was not loaded"
vm 'hyprctl eval "fuze.pads.toggle(\"test\")" >/dev/null'
wait_for "special:test true" "$pad_state" 40 \
  || fail "scratchpads: the pad did not open its app floating in special:test"
width=$(vm "$pad_width")
monitor_width=$(vm 'hyprctl monitors -j | jq ".[0].width / .[0].scale"')
ratio=$(vm 'fuze config get theme.scratchpad.size')
awk -v w="$width" -v m="$monitor_width" -v r="$ratio" 'BEGIN { exit !(w > m * r - 4 && w < m * r + 4) }' \
  || fail "scratchpads: pad width $width is not ${ratio} of $monitor_width"

vm 'hyprctl eval "fuze.pads.toggle_last()" >/dev/null'
wait_for "" "$open_special" || fail "scratchpads: toggle_last did not close the open pad"

vm 'hyprctl eval "fuze.pads.toggle_last()" >/dev/null'
wait_for "special:test" "$open_special" || fail "scratchpads: toggle_last did not reopen the last pad"

vm 'hyprctl dispatch "hl.dsp.focus({ window = \"class:^be\\\\.fuze\\\\.padtest$\" })" >/dev/null; hyprctl eval "fuze.pads.float_or_detach()" >/dev/null'
wait_for "false false" "$pad_tiled" \
  || fail "scratchpads: detach did not move the pad window into the tiling"

vm 'hyprctl dispatch "hl.dsp.focus({ window = \"class:^be\\\\.fuze\\\\.padtest$\" })" >/dev/null; hyprctl eval "fuze.pads.float_or_detach()" >/dev/null'
wait_for "special:test true" "$pad_state" \
  || fail "scratchpads: the detached window did not go back to its pad"

pass "scratchpads: open, close, reopen, detach, reattach"

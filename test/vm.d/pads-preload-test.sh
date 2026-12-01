#!/bin/bash
# At login every pad's app starts hidden in its pad, a browser-like pad too; nothing shows, and a
# pad that already holds its window is not started twice.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

existing=$( (addresses be.fuze.preloadone; addresses be.fuze.preloadmulti) )
cleanup() {
  close_new be.fuze.preloadone "$existing"
  close_new be.fuze.preloadmulti "$existing"
  vm 'rm -f ~/.config/fuze/scratchpads.toml ~/.local/share/applications/preload*.desktop; hyprctl reload >/dev/null' || true
}
trap cleanup EXIT

# shellcheck disable=SC2016 # expanded in the VM
vm 'mkdir -p ~/.local/share/applications ~/.config/fuze
for pad in preloadone preloadmulti; do
  printf "[Desktop Entry]\nType=Application\nName=%s\nExec=env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.%s\n" $pad $pad > ~/.local/share/applications/$pad.desktop
done
printf "[[pads]]\nname = \"one\"\napp = \"preloadone\"\nclass = \"be.fuze.preloadone\"\n\n[[pads]]\nname = \"multi\"\napp = \"preloadmulti\"\nclass = \"be.fuze.preloadmulti\"\nmulti = true\n" > ~/.config/fuze/scratchpads.toml
hyprctl reload >/dev/null'
wait_for true "hyprctl workspacerules -j | jq 'any(.[]; .workspaceString == \"special:multi\")'" \
  || fail "pads preload: the test pads were not loaded"

windows="hyprctl clients -j | jq -r '[.[] | select(.class | startswith(\"be.fuze.preload\")) | \"\\(.workspace.name) \\(.floating)\"] | sort | join(\",\")'"
open_special="hyprctl monitors -j | jq -r '.[] | select(.focused) | .specialWorkspace.name'"
vm 'hyprctl eval "fuze.pads.preload()" >/dev/null'
wait_for "special:multi true,special:one true" "$windows" 60 || fail "pads preload: the apps did not start in their pads"
[[ ! $(vm "$open_special") =~ ^special:(one|multi)$ ]] || fail "pads preload: a pad showed while its app started"

vm 'hyprctl eval "fuze.pads.preload()" >/dev/null'
sleep 3
[[ $(vm "$windows") == "special:multi true,special:one true" ]] || fail "pads preload: a pad holding its window started it again"
pass "pads preload: every pad's app starts hidden in its pad, once"

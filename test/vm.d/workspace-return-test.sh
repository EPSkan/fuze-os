#!/bin/bash
# Two virtual connectors expose one screen identity, like moving a cable from HDMI to USB-C.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

existing=$(addresses be.fuze.porttest)
cleanup() {
  close_new be.fuze.porttest "$existing"
  vm "hyprctl eval 'if fuze_test_monitors then hl.get_monitors = fuze_test_monitors; fuze_test_monitors = nil end'; hyprctl output remove FUZE-PORT-A; hyprctl output remove FUZE-PORT-B; hyprctl reload" >/dev/null 2>&1 || true
}
trap cleanup EXIT
fixture=$(cat <<'LUA'
fuze_test_monitors = hl.get_monitors
hl.get_monitors = function()
  local monitors = fuze_test_monitors()
  for index, monitor in ipairs(monitors) do
    if monitor.name == "FUZE-PORT-A" or monitor.name == "FUZE-PORT-B" then
      monitors[index] = setmetatable({ description = "Fuze port test serial 123" }, { __index = monitor })
    end
  end
  return monitors
end
LUA
)
vm "hyprctl eval '$fixture' >/dev/null; hyprctl output create headless FUZE-PORT-A >/dev/null"
wait_for true 'hyprctl monitors -j | jq "any(.[]; .name == \"FUZE-PORT-A\")"' || fail "workspace-return: the first connector did not appear"
vm 'hyprctl dispatch "hl.dsp.focus({monitor=\"FUZE-PORT-A\"})" >/dev/null; hyprctl dispatch "hl.dsp.exec_cmd(\"env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.porttest\")" >/dev/null'
wait_for 1 "$(count_of be.fuze.porttest)" 60 || fail "workspace-return: the window did not open"
workspace=$(vm 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.porttest\") | .workspace.id"')
vm 'hyprctl output remove FUZE-PORT-A >/dev/null'
wait_for false 'hyprctl monitors -j | jq "any(.[]; .name == \"FUZE-PORT-A\")"' || fail "workspace-return: the first connector did not disappear"
vm "hyprctl reload >/dev/null; hyprctl eval '$fixture' >/dev/null"
vm 'hyprctl output create headless FUZE-PORT-B >/dev/null'
state="hyprctl monitors -j | jq -r '.[] | select(.name == \"FUZE-PORT-B\") | .activeWorkspace.id'"
wait_for "$workspace" "$state" || fail "workspace-return: the visible workspace did not follow the screen identity"
external=$(vm 'hyprctl monitors -j | jq -r ".[] | select(.name == \"FUZE-PORT-B\") | .id"')
wait_for "$external" 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.porttest\") | .monitor"' || fail "workspace-return: the window stayed on the backup screen"
"$ROOT/tools/vm" shot "$ROOT/build/workspace-return.png" >/dev/null
pass "workspace-return: workspace and visible window return through a different connector after reload"

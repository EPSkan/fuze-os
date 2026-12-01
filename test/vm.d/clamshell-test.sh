#!/bin/bash
# A simulated panel gives way to an external screen, and returns with its settings on unplug/open.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

screen=$(vm 'fuze displays list | jq -r ".[0].key"')
connector=$(vm 'fuze displays list | jq -r ".[0].name"')
existing=$(addresses be.fuze.lidtest)
fixture_installed=false
cleanup() {
  input_stop
  if [[ $fixture_installed == true ]]; then vm 'sudo rm -f /usr/local/bin/fuze-hw-internal-display'; fi
  vm "fuze displays reset '$screen'; hyprctl output remove FUZE-LID; hyprctl reload" >/dev/null 2>&1 || true
  close_new be.fuze.lidtest "$existing"
  if [[ $(vm 'fuze-shell ipc call lock isLocked') == true ]]; then
    type_password d e v
  fi
}
trap cleanup EXIT
vm 'test ! -e /usr/local/bin/fuze-hw-internal-display' || fail "clamshell: the helper fixture already exists"
vm "printf '#!/bin/bash\\necho %s\\n' '$connector' | sudo install -m 755 /dev/stdin /usr/local/bin/fuze-hw-internal-display"
fixture_installed=true
vm "fuze displays set '$screen' --mode 1920x1080@60.00 --scale 1.25 --rotation 90"
vm 'echo "dev:dev" | sudo chpasswd; sudo faillock --user dev --reset; hyprctl dispatch "hl.dsp.exec_cmd(\"env LIBGL_ALWAYS_SOFTWARE=1 ghostty --class=be.fuze.lidtest\")" >/dev/null'
wait_for 1 "$(count_of be.fuze.lidtest)" 60 || fail "clamshell: the window did not open"
vm 'hyprctl dispatch "hl.dsp.focus({window=\"class:be.fuze.lidtest\"})" >/dev/null'
wait_for be.fuze.lidtest 'hyprctl activewindow -j | jq -r .class' || fail "clamshell: the panel window was not active"
input_start lid
input_send 1
wait_for true 'fuze-shell ipc call lock isLocked' || fail "clamshell: closing did not lock"
wait_for "$connector" 'fuze-shell ipc call lock focusedOutput' || fail "clamshell: the panel lock field is not ready"
panel="hyprctl monitors -j | jq 'any(.[]; .name == \"$connector\")'"
[[ $(vm "$panel") == true ]] || fail "clamshell: closing with no external screen disabled the panel"

vm 'hyprctl output create headless FUZE-LID >/dev/null'
wait_for false "$panel" || fail "clamshell: connecting while closed did not disable the panel"
external=$(vm 'hyprctl monitors -j | jq -r ".[] | select(.name == \"FUZE-LID\") | .id"')
wait_for "$external" 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.lidtest\") | .monitor"' || fail "clamshell: the window did not reach the external screen"
workspace=$(vm 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.lidtest\") | .workspace.id"')
wait_for "$workspace" 'hyprctl monitors -j | jq -r ".[] | select(.name == \"FUZE-LID\") | .activeWorkspace.id"' || fail "clamshell: the moved window's workspace is hidden"
wait_for FUZE-LID 'fuze-shell ipc call lock focusedOutput' || fail "clamshell: the connected lock field is not ready"
vm 'hyprctl output remove FUZE-LID >/dev/null'
wait_for true "$panel" 60 || fail "clamshell: unplugging left no usable panel"
state="hyprctl monitors -j | jq -r '.[] | select(.name == \"$connector\") | \"\\(.width)x\\(.height) \\(.scale) \\(.transform)\"'"
wait_for '1920x1080 1.25 1' "$state" || fail "clamshell: unplugging lost the configured mode, scale or rotation"
wait_for "$connector" 'fuze-shell ipc call lock focusedOutput' || fail "clamshell: the restored lock field is not ready"

vm 'hyprctl output create headless FUZE-LID >/dev/null'
wait_for false "$panel" || fail "clamshell: reconnecting did not disable the panel"
input_send 0
wait_for true "$panel" 60 || fail "clamshell: opening did not restore the panel"
wait_for '1920x1080 1.25 1' "$state" || fail "clamshell: opening lost the configured mode, scale or rotation"
[[ $(vm 'fuze-shell ipc call lock isLocked') == true ]] || fail "clamshell: opening bypassed the lock"
wait_for FUZE-LID 'fuze-shell ipc call lock focusedOutput' || fail "clamshell: the external lock field is not ready"
type_password d e v
wait_for false 'fuze-shell ipc call lock isLocked' || fail "clamshell: the test password did not unlock"
workspace=$(vm 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.lidtest\") | .workspace.id"')
vm "hyprctl dispatch 'hl.dsp.workspace.move({workspace=$workspace,monitor=\"FUZE-LID\"})' >/dev/null"
vm 'hyprctl dispatch "hl.dsp.focus({window=\"class:be.fuze.lidtest\"})" >/dev/null'
input_send 1
wait_for false "$panel" || fail "clamshell: docked closing did not disable the panel"
[[ $(vm 'fuze-shell ipc call lock isLocked') == false ]] || fail "clamshell: docked closing locked the working session"
wait_for "$workspace" 'hyprctl monitors -j | jq -r ".[] | select(.name == \"FUZE-LID\") | .activeWorkspace.id"' || fail "clamshell: an empty panel workspace hid the external window"
vm 'hyprctl output remove FUZE-LID >/dev/null'
wait_for true "$panel" 60 || fail "clamshell: removing the last external screen did not restore the panel"
wait_for true 'fuze-shell ipc call lock isLocked' || fail "clamshell: removing the last external screen while closed did not lock"
internal=$(vm "hyprctl monitors -j | jq -r '.[] | select(.name == \"$connector\") | .id'")
wait_for "$internal" 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.lidtest\") | .monitor"' || fail "clamshell: the window did not return to the panel"
input_send 0
wait_for '1920x1080 1.25 1' "$state" || fail "clamshell: final reopening lost the saved settings"
pass "clamshell: undocked lock, docked work, unplug lock, window migration and saved settings"

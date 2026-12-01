#!/bin/bash
# Typing on the hovered field launches its first result with either Enter key, without a click.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

focused='hyprctl activewindow -j | jq -r .class'
mode='fuze-shell ipc call island mode'
existing=$(addresses com.mitchellh.ghostty)
settings=$(addresses be.fuze.Settings)
cleanup() {
  vm 'fuze-shell ipc call launcher close' || true
  close_new com.mitchellh.ghostty "$existing"
  close_new be.fuze.Settings "$settings"
}
trap cleanup EXIT
vm 'fuze-shell ipc call launcher close; hyprctl dispatch "hl.dsp.focus({ workspace = 8 })" >/dev/null'
vm 'hyprctl dispatch "hl.dsp.exec_cmd(\"uwsm app -- fuze-settings\")" >/dev/null'
wait_for be.fuze.Settings "$focused" || fail "spotlight: Settings did not open as the focus fixture"
read -r x y width height < <(vm "hyprctl monitors -j | jq -r '.[] | select(.focused) | \"\(.x) \(.y) \((.width / .scale) | floor) \((.height / .scale) | floor)\"'")
line=$(( y + $(vm 'fuze config get theme.window.gap_outer') + $(vm 'fuze config get theme.island.height') / 2 ))
for enter in ret kp_enter click; do
  if [[ $enter == click ]]; then
    vm 'hyprctl eval "fuze.windows.minimize(\"class:com.mitchellh.ghostty\")" >/dev/null'
    wait_for special:minimized 'hyprctl clients -j | jq -r ".[] | select(.class == \"com.mitchellh.ghostty\") | .workspace.name"' || fail "spotlight: the terminal did not minimize"
  fi
  vm 'hyprctl dispatch "hl.dsp.focus({window=\"class:be.fuze.Settings\"})" >/dev/null'
  wait_for be.fuze.Settings "$focused" || fail "spotlight: the focus fixture was not active"
  "$ROOT/tools/vm" move $(( x + width / 2 )) $(( y + height / 2 ))
  "$ROOT/tools/vm" move $(( x + width / 2 - 60 )) "$line"
  key g
  key h
  wait_for launcher "$mode" || fail "spotlight: typing under the pointer did not open results"
  if [[ $enter == click ]]; then
    name=$(vm "fuze config export --format json | jq '.theme.font.px.body | floor'")
    result_y=$(( line + $(vm 'fuze config get theme.island.height') / 2 + name * 7 / 4 + name / 2 ))
    "$ROOT/tools/vm" click $(( x + width / 2 )) "$result_y"
  else
    key "$enter"
  fi
  wait_for com.mitchellh.ghostty "$focused" || fail "spotlight: $enter did not activate the first result for 'gh'"
  wait_for idle "$mode" || fail "spotlight: $enter left the launcher open"
done
"$ROOT/tools/vm" shot "$ROOT/build/spotlight-focus.png" >/dev/null
pass "spotlight: both Enter keys and a click launch the first result from hover typing"

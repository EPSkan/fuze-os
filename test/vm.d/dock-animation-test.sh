#!/bin/bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

before=$(addresses org.gnome.Nautilus)
cleanup() {
  close_new org.gnome.Nautilus "$before" >/dev/null 2>&1 || true
  # shellcheck disable=SC2016
  vm 'for key in enabled pinned show_running show_trash magnification autohide position minimize_effect; do fuze config reset dock.$key; done; fuze config reset theme.animation.enabled' >/dev/null 2>&1 || true
}
trap cleanup EXIT
vm 'fuze config set theme.animation.enabled true; fuze config set dock.enabled true; fuze config set dock.autohide false; fuze config set dock.show_trash false; fuze config set dock.magnification 1; fuze config set dock.pinned "[\"org.gnome.Nautilus\"]"; hyprctl dispatch "hl.dsp.exec_cmd(\"uwsm app -- nautilus --new-window\")"' >/dev/null
wait_for true "hyprctl clients -j | jq '[.[] | select(.class == \"org.gnome.Nautilus\")] | length > $(wc -w <<< "$before")'" 60 || fail "dock animation: Files did not open"
address=$(addresses org.gnome.Nautilus | tail -n1)
vm "hyprctl dispatch 'hl.dsp.focus({window=\"address:$address\"})' >/dev/null"
wait_for "$address" 'hyprctl activewindow -j | jq -r .address' || fail "dock animation: the fixture is not focused"
client="hyprctl clients -j | jq '.[] | select(.address == \"$address\")'"
workspace=$(vm "$client | jq -r .workspace.name")

for edge in bottom left right; do
  for effect in genie scale none; do
    vm "fuze config set dock.position $edge; fuze config set dock.minimize_effect $effect" >/dev/null
    # Targets are refreshed by a shell heartbeat after each configuration reload.
    sleep 1.2
    expected=true
    [[ $effect == none ]] && expected=false
    result=$(vm "hyprctl eval 'assert(fuze.windows.minimize(\"address:$address\") == $expected)'" 2>&1) || fail "dock animation: $edge/$effect: $result"
    wait_for special:minimized "$client | jq -r .workspace.name" || fail "dock animation: did not minimize"
    result=$(vm "hyprctl eval 'assert(fuze.windows.activate(\"address:$address\") == $expected)'" 2>&1) || fail "dock animation: restore $edge/$effect: $result"
    wait_for "$workspace" "$client | jq -r .workspace.name" || fail "dock animation: did not restore the original workspace"
  done
done

vm 'fuze config set dock.minimize_effect genie; fuze config set theme.animation.enabled false' >/dev/null
sleep 1.2
result=$(vm "hyprctl eval 'assert(fuze.windows.minimize(\"address:$address\") == false)'" 2>&1) || fail "dock animation: disabled animations: $result"
vm "hyprctl eval 'fuze.windows.activate(\"address:$address\")'" >/dev/null
wait_for "$workspace" "$client | jq -r .workspace.name" || fail "dock animation: disabled animations did not restore"
pass "dock animation: native capture on three edges, all effects, rapid restore and disabled animations"

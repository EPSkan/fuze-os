#!/bin/bash
# The dock, once turned on: it shows on the screen and keeps windows off it, a click on a pinned
# app opens it, dragging an icon reorders the pinned apps, dragging it away unpins it, and turning
# it off takes it away.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

layers="hyprctl layers -j | jq '[.. | objects | select(.namespace? == \"fuze-dock\")] | length'"
nautilus=$(count_of org.gnome.Nautilus)
cleanup() {
  vm "for key in enabled pinned show_running show_trash autohide position magnification; do fuze config reset dock.\$key; done; nautilus -q" >/dev/null 2>&1 || true
}
trap cleanup EXIT
cleanup
vm "hyprctl dispatch 'hl.dsp.focus({ workspace = 16 })' >/dev/null"

# Only pinned apps, so where each icon sits is known.
vm 'fuze config set dock.show_running false; fuze config set dock.show_trash false; fuze config set dock.pinned "[\"org.gnome.Nautilus\", \"com.mitchellh.ghostty\", \"be.fuze.Settings\"]"; fuze config set dock.enabled true'
wait_for 1 "$layers" 30 || fail "dock: not shown once turned on"

read -r width height < <(vm "hyprctl monitors -j | jq -r '.[0] | \"\((.width / .scale) | floor) \((.height / .scale) | floor)\"'")
size=$(vm 'fuze config get dock.icon_size')
padding=$(vm 'fuze config get theme.dock.padding')
gap=$(vm 'fuze config get theme.dock.gap')
margin=$(vm 'fuze config get theme.window.gap_outer')
# Centre of the icon at `index` among three, in logical pixels.
length=$(( 3 * size + 2 * gap + 2 * padding ))
icon_x() { echo $(( (width - length) / 2 + padding + $1 * (size + gap) + size / 2 )); }
icon_y=$(( height - margin - padding - size / 2 ))

before=$(vm "$nautilus")
"$ROOT/tools/vm" click "$(icon_x 0)" "$icon_y"
wait_for $(( before + 1 )) "$nautilus" 60 || fail "dock: a click on Files did not open it"
bottom=$(vm "hyprctl clients -j | jq '[.[] | select(.class == \"org.gnome.Nautilus\") | .at[1] + .size[1]] | max'")
(( bottom <= height - margin - size - 2 * padding )) || fail "dock: a window covers the dock (bottom at $bottom)"

"$ROOT/tools/vm" drag "$(icon_x 0)" "$icon_y" "$(icon_x 2)" "$icon_y"
wait_for '["com.mitchellh.ghostty","be.fuze.Settings","org.gnome.Nautilus"]' "fuze config get dock.pinned --json | jq -c ." \
  || fail "dock: dragging Files to the end did not reorder the pinned apps"
"$ROOT/tools/vm" drag "$(icon_x 0)" "$icon_y" "$(icon_x 0)" $(( height / 2 ))
wait_for '["be.fuze.Settings","org.gnome.Nautilus"]' "fuze config get dock.pinned --json | jq -c ." \
  || fail "dock: dragging an icon away did not unpin it"

vm 'fuze config set dock.pinned "[\"org.gnome.Nautilus\"]"; fuze config set dock.magnification 1'
files=$(addresses org.gnome.Nautilus | tail -n1)
client="hyprctl clients -j | jq '.[] | select(.address == \"$files\")'"
workspace=$(vm "$client | jq -r .workspace.name")
reserve=$(( margin + size + 2 * padding ))
for edge in left right; do
  vm "fuze config set dock.position $edge"
  index=0
  [[ $edge == right ]] && index=2
  wait_for "$reserve" "hyprctl monitors -j | jq '.[0].reserved[$index]'" || fail "dock: $edge does not reserve space"
  if [[ $edge == left ]]; then
    icon_x=$(( margin + padding + size / 2 ))
    wait_for true "$client | jq '.at[0] >= $reserve'" || fail "dock: a window covers the left dock"
  else
    icon_x=$(( width - margin - padding - size / 2 ))
    wait_for true "$client | jq '.at[0] + .size[0] <= $(( width - reserve ))'" || fail "dock: a window covers the right dock"
  fi
  vm "hyprctl eval 'fuze.windows.minimize(\"address:$files\")'" >/dev/null
  wait_for special:minimized "$client | jq -r .workspace.name" || fail "dock: Files did not minimize"
  "$ROOT/tools/vm" click "$icon_x" $(( height / 2 ))
  wait_for "$workspace" "$client | jq -r .workspace.name" || fail "dock: $edge does not restore Files"
  vm 'fuze config set dock.autohide true'
  wait_for 0 "hyprctl monitors -j | jq '.[0].reserved[$index]'" || fail "dock: autohiding $edge still reserves space"
  vm 'fuze config set dock.autohide false'
done

vm 'fuze config set dock.enabled false'
wait_for 0 "$layers" || fail "dock: still shown once turned off"
pass "dock: opens, reorders, unpins, reserves space, restores and autohides on both sides, goes away"

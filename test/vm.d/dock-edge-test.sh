#!/bin/bash
# A pointer pushed against the screen edge is on the dock, as on macOS: on the last line of pixels,
# under an icon, that icon swells, and sliding along the edge swells the icons one by one. On the
# bottom, left and right edges, and autohidden. A click there opens the app of that icon.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

cleanup() {
  vm "for key in enabled pinned show_running show_trash autohide position magnification; do fuze config reset dock.\$key; done; nautilus -q" >/dev/null 2>&1 || true
}
trap cleanup EXIT
cleanup
vm "hyprctl dispatch 'hl.dsp.focus({ workspace = 16 })' >/dev/null"
vm 'fuze config set dock.enabled true; fuze config set dock.show_running false; fuze config set dock.show_trash false; fuze config set dock.magnification 2; fuze config set dock.pinned "[\"org.gnome.Nautilus\", \"com.mitchellh.ghostty\", \"be.fuze.Settings\"]"'

read -r name mx my mw mh < <(vm "hyprctl monitors -j | jq -r '.[0] | \"\(.name) \(.x) \(.y) \((.width / .scale) | floor) \((.height / .scale) | floor)\"'")
size=$(vm 'fuze config get dock.icon_size')
padding=$(vm 'fuze config get theme.dock.padding')
gap=$(vm 'fuze config get theme.dock.gap')
margin=$(vm 'fuze config get theme.window.gap_outer')
length=$(( 3 * size + 2 * gap + 2 * padding ))
layer="hyprctl layers -j | jq -r '.\"$name\".levels[][] | select(.namespace == \"fuze-dock\")'"
# Between the top of an icon at rest and the top of the same icon swollen to twice its size.
probe_depth=$(( margin + padding + size * 3 / 2 ))

# A few pixels of the screen around a point, as a checksum: whether something was drawn there.
pixels() { vm "grim -g '$(( $1 - 3 )),$(( $2 - 3 )) 6x6' -t ppm - | md5sum"; }

for case in bottom left right autohide; do
  edge=$case autohide=false
  [[ $case == autohide ]] && edge=bottom autohide=true
  vm "fuze config set dock.position $edge; fuze config set dock.autohide $autohide"
  case $edge in
    bottom) placed=".w > .h" ;;
    left) placed=".h > .w and .x == $mx" ;;
    right) placed=".h > .w and .x + .w == $(( mx + mw ))" ;;
  esac
  wait_for true "$layer | jq '$placed'" || fail "dock edge: the dock did not move to the $edge edge"
  read -r lx ly lw lh < <(vm "$layer | jq -r '\"\(.x) \(.y) \(.w) \(.h)\"'")
  "$ROOT/tools/vm" move $(( mx + mw / 2 )) $(( my + mh / 2 ))
  sleep 1
  for index in 0 1 2; do
    if [[ $edge == bottom ]]; then
      along=$(( lx + (lw - length) / 2 + padding + index * (size + gap) + size / 2 ))
      at_edge=("$along" $(( my + mh - 1 )))
      probe=("$along" $(( my + mh - probe_depth )))
    else
      along=$(( ly + (lh - length) / 2 + padding + index * (size + gap) + size / 2 ))
      at_edge=("$mx" "$along")
      probe=($(( mx + probe_depth )) "$along")
      [[ $edge == right ]] && at_edge=($(( mx + mw - 1 )) "$along") probe=($(( mx + mw - probe_depth )) "$along")
    fi
    rest[index]=$(pixels "${probe[@]}")
    edges[index]="${at_edge[*]}" probes[index]="${probe[*]}"
  done
  [[ $case == bottom ]] && files_edge=${edges[0]}
  for index in 0 1 2; do
    # shellcheck disable=SC2086
    "$ROOT/tools/vm" move ${edges[index]}
    tries=20
    # shellcheck disable=SC2086
    until [[ $(pixels ${probes[index]}) != "${rest[index]}" ]]; do
      (( --tries )) || fail "dock edge: $case: the pointer on the edge does not swell icon $index"
      sleep 0.3
    done
  done
  "$ROOT/tools/vm" move $(( mx + mw / 2 )) $(( my + mh / 2 ))
done
vm 'fuze config set dock.autohide false'
sleep 1
# shellcheck disable=SC2086
"$ROOT/tools/vm" click $files_edge
wait_for 1 "$(count_of org.gnome.Nautilus)" 60 \
  || fail "dock edge: a click on the screen edge under Files did not open it"
pass "dock edge: the pointer on the screen edge swells the icons one by one and a click there opens the app, bottom, left, right and autohidden"

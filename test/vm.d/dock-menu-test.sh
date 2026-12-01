#!/bin/bash
# A long dock menu keeps its first window reachable and scrolls to the app actions.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

class=be.fuze.dockmenu
before=$(addresses "$class")
cleanup() {
  close_new "$class" "$before" >/dev/null 2>&1 || true
  vm 'rm -f ~/.local/share/applications/be.fuze.dockmenu.desktop' >/dev/null 2>&1 || true
  # shellcheck disable=SC2016
  vm 'for key in enabled pinned show_running show_trash magnification autohide position; do fuze config reset dock.$key; done' >/dev/null 2>&1 || true
}
trap cleanup EXIT

vm 'mkdir -p ~/.local/share/applications; printf "[Desktop Entry]\nType=Application\nName=Dock menu test\nExec=ghostty --class=be.fuze.dockmenu\nIcon=com.mitchellh.ghostty\nStartupWMClass=be.fuze.dockmenu\n" > ~/.local/share/applications/be.fuze.dockmenu.desktop'
vm 'systemctl --user restart fuze-shell'
vm 'fuze config set dock.enabled true; fuze config set dock.position bottom; fuze config set dock.autohide false; fuze config set dock.show_running false; fuze config set dock.show_trash false; fuze config set dock.magnification 1; fuze config set dock.pinned "[\"be.fuze.dockmenu\"]"; hyprctl dispatch "hl.dsp.focus({ workspace = 16 })" >/dev/null'
count="hyprctl clients -j | jq '[.[] | select(.title | startswith(\"dock-menu-\"))] | length'"
for index in {1..10}; do
  vm "hyprctl dispatch 'hl.dsp.exec_cmd(\"uwsm app -- ghostty --class=be.fuze.dockmenu --title=dock-menu-$index\")' >/dev/null"
  wait_for "$index" "$count" 60 || fail "dock menu: test window $index did not open"
done

read -r width height < <(vm "hyprctl monitors -j | jq -r '.[0] | \"\((.width / .scale) | floor) \((.height / .scale) | floor)\"'")
size=$(vm 'fuze config get dock.icon_size')
padding=$(vm 'fuze config get theme.dock.padding')
margin=$(vm 'fuze config get theme.window.gap_outer')
menu_height=$(vm 'fuze config get theme.dock.menu_height')
row_height=$(vm 'fuze config get theme.island.row_height')
x=$(( width / 2 ))
icon_y=$(( height - margin - padding - size / 2 ))
top=$(( height - margin - size - 2 * padding - menu_height ))

active=$(vm 'hyprctl activewindow -j | jq -r .address')
"$ROOT/tools/vm" move "$x" "$icon_y"
"$ROOT/tools/vm" button wheel-down down
"$ROOT/tools/vm" button wheel-down up
wait_for true "hyprctl activewindow -j | jq '.address != \"$active\"'" || fail "dock: scrolling did not cycle windows"
"$ROOT/tools/vm" button wheel-up down
"$ROOT/tools/vm" button wheel-up up
wait_for "$active" 'hyprctl activewindow -j | jq -r .address' || fail "dock: scrolling backward did not restore the previous window"

open_menu() {
  "$ROOT/tools/vm" move "$x" "$icon_y"
  "$ROOT/tools/vm" button right down
  "$ROOT/tools/vm" button right up
}
seen=""
for index in {0..3}; do
  open_menu
  "$ROOT/tools/vm" click "$x" $(( top + padding + (2 * index + 1) * row_height / 2 ))
  title=$(vm 'hyprctl activewindow -j | jq -r .title')
  [[ $title == dock-menu-* ]] || fail "dock menu: a window row did not activate its window"
  ! grep -qx "$title" <<<"$seen" || fail "dock menu: a window row is missing from the long list"
  seen+="$title"$'\n'
done

open_menu
"$ROOT/tools/vm" move "$x" $(( top + menu_height / 2 ))
for _ in {1..12}; do
  "$ROOT/tools/vm" button wheel-down down
  "$ROOT/tools/vm" button wheel-down up
done
gap=$(vm 'fuze config get theme.dock.gap')
"$ROOT/tools/vm" click "$x" $(( height - margin - size - 3 * padding - gap - row_height / 2 ))
wait_for 0 "$count" 60 || fail "dock menu: cannot scroll to Close All Windows"
pass "dock menu: wheel cycles both ways, every window and the actions stay reachable with ten windows"

#!/bin/bash
# Every toolkit paints its windows with the theme's `surface`: libadwaita (Files and Settings,
# which once showed two grays), GTK 3, Qt 6 and Qt 5. Then a switch to light reaches the open
# windows, without restarting them, and dark comes back.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

# No GTK 3 app ships with the base system: the test brings GTK's own demo.
vm 'pacman -Q gtk3-demos >/dev/null 2>&1 || sudo pacman -S --noconfirm --needed gtk3-demos >/dev/null'

# class|command, each on its own workspace from 11 so every window fills its screen, launched as
# the launcher does (uwsm app: the session environment, with QT_QPA_PLATFORMTHEME).
apps=(
  "org.gnome.Nautilus|nautilus --new-window"
  "be.fuze.Settings|fuze-settings"
  "gtk3-widget-factory|gtk3-widget-factory"
  "qt6ct|qt6ct"
  "qt5ct|qt5ct"
)
classes=$(printf '%s\n' "${apps[@]}" | cut -d'|' -f1 | paste -sd'|' -)
cleanup() {
  vm "pkill -x gtk3-widget-fac; pkill -x qt6ct; pkill -x qt5ct; pkill -x fuze-settings; nautilus -q" >/dev/null 2>&1 || true
  vm 'fuze config reset appearance.mode; fuze config reset appearance.translucent' >/dev/null 2>&1 || true
  vm "hyprctl dispatch 'hl.dsp.focus({ workspace = 1 })' >/dev/null" || true
}
trap cleanup EXIT
cleanup
# The surface itself, not the glass: translucent, a window shows the wallpaper through it.
vm 'fuze config set appearance.translucent false' >/dev/null

# One pixel of the screen, as rrggbb.
pixel() { vm "grim -g '$1,$2 1x1' -t ppm - | tail -c 3 | od -An -tx1 | tr -d ' \n'"; }

workspace=11
for app in "${apps[@]}"; do
  class=${app%%|*}
  vm "hyprctl dispatch 'hl.dsp.focus({ workspace = $workspace })' >/dev/null; hyprctl dispatch 'hl.dsp.exec_cmd(\"uwsm app -- ${app#*|}\")' >/dev/null"
  wait_for 1 "hyprctl clients -j | jq '[.[] | select(.class == \"$class\" and .workspace.id == $workspace)] | length'" 60 \
    || fail "toolkits: $class did not open"
  workspace=$(( workspace + 1 ))
done

# The middle of each window's bottom edge: content, not sidebar or toolbar, in every app here.
check() {
  local mode=$1 expected workspace=11 app class geometry x y w h actual
  expected=$(vm "fuze config get theme.color.$mode.surface" | tr -d '#')
  for app in "${apps[@]}"; do
    class=${app%%|*}
    vm "hyprctl dispatch 'hl.dsp.focus({ workspace = $workspace })' >/dev/null"
    geometry=$(vm "hyprctl clients -j | jq -r '.[] | select(.class == \"$class\" and .workspace.id == $workspace) | \"\(.at[0]) \(.at[1]) \(.size[0]) \(.size[1])\"'")
    read -r x y w h <<<"$geometry"
    # A window shown again draws its next frame a moment later.
    for _ in 1 2 3 4 5 6 7 8 9 10; do
      actual=$(pixel $(( x + w / 2 )) $(( y + h - 6 )))
      [[ $actual == "$expected" ]] && break
      sleep 0.5
    done
    [[ $actual == "$expected" ]] || fail "toolkits: $class shows #$actual in $mode mode, the theme's surface is #$expected"
    workspace=$(( workspace + 1 ))
  done
}

check dark
vm 'fuze config set appearance.mode light'
check light
vm 'fuze config reset appearance.mode'
check dark
pass "toolkits: GTK 4, GTK 3, Qt 6 and Qt 5 share the theme's surface, light and dark live (${classes//|/, })"

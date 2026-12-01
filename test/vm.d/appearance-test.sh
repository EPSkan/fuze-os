#!/bin/bash
# Apps follow the appearance setting: dark at login, light and back live, as the portal tells them,
# with the icon theme of Fuze's red: its red folders and its app drawings in red.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
trap "vm 'fuze config reset appearance.mode' >/dev/null 2>&1 || true" EXIT

scheme='gsettings get org.gnome.desktop.interface color-scheme'
portal='busctl --user call org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop org.freedesktop.portal.Settings ReadOne ss org.freedesktop.appearance color-scheme'

wait_for "'prefer-dark'" "$scheme" || fail "appearance: apps are not dark at login"
wait_for "v u 1" "$portal" || fail "appearance: the portal does not report dark to apps"
vm 'fuze config set appearance.mode light'
wait_for "'prefer-light'" "$scheme" || fail "appearance: switching to light did not reach apps"
# Light said outright: with no preference, Chromium guesses from the GTK theme's name, which
# changes after the scheme, and stayed dark.
wait_for "v u 2" "$portal" || fail "appearance: the portal does not report light to apps"
vm 'fuze config reset appearance.mode'
wait_for "'prefer-dark'" "$scheme" || fail "appearance: reset did not bring dark back"
wait_for "'FuzeApps-red-fuze'" 'gsettings get org.gnome.desktop.interface icon-theme' || fail "appearance: apps do not use the Fuze icons"
vm 'cmp /usr/share/icons/FuzeApps-red-fuze/scalable/places/folder.svg /usr/share/icons/FuzeApps-red/scalable/places/folder.svg' || fail "appearance: the folders are not the red ones"
# Fonts, cursor and icons are the theme's for every toolkit.
ui=$(vm 'fuze config get theme.font.ui')
mono=$(vm 'fuze config get theme.font.mono')
cursor=$(vm 'fuze config get theme.cursor.name')
wait_for "$ui" "fc-match -f '%{family[0]}' sans-serif" || fail "appearance: sans-serif is not $ui"
wait_for "$mono" "fc-match -f '%{family[0]}' monospace" || fail "appearance: monospace is not $mono"
wait_for "'$cursor'" 'gsettings get org.gnome.desktop.interface cursor-theme' || fail "appearance: GTK cursor is not $cursor"
qt=$(vm 'cat ~/.config/qt6ct/qt6ct.conf ~/.config/qt5ct/qt5ct.conf')
[[ $(grep -c "^general=\"$ui," <<<"$qt") == 2 ]] || fail "appearance: Qt does not use $ui"
[[ $(grep -c "^icon_theme=$(vm 'fuze config get theme.icons.name')$" <<<"$qt") == 2 ]] || fail "appearance: Qt does not use the theme icons"
[[ $(vm 'systemctl --user show-environment | grep -c "^QT_QPA_PLATFORMTHEME=qt5ct$"') == 1 ]] || fail "appearance: Qt apps do not read qt5ct and qt6ct"
pass "appearance: dark at login, light and back live, red folders, theme fonts, cursor and icons everywhere"

original_pace=$(vm 'fuze config get theme.animation.pace')
trap 'vm "fuze config set theme.animation.pace $original_pace"' EXIT
# Hyprland adds private animations of its own; only the configured public ones follow the theme.
animations='hyprctl animations -j | jq -c '\''.[0] | map(select(.overridden and .enabled and (.name | startswith("__") | not))) | map({name,speed}) | sort_by(.name)'\'''
baseline=$(vm "$animations")
for pace in 5 10; do
  vm "fuze config set theme.animation.pace $pace"
  expected=$(jq -c --argjson original "$original_pace" --argjson pace "$pace" 'map(.speed *= ($pace / $original))' <<< "$baseline")
  wait_for true "$animations | jq --argjson expected '$expected' '. == \$expected'" || fail "appearance: Hyprland did not follow animation pace $pace"
  qml_probe 'animation pace passed' "FUZE_EXPECTED_PACE=$pace" <<'QML'
import QtQuick
import Quickshell
import qs.Commons
ShellRoot {
  Timer {
    interval: 50
    running: Settings.ready
    onTriggered: {
      if (Settings.theme.animation.pace !== Number(Quickshell.env("FUZE_EXPECTED_PACE"))) { Qt.exit(1); return }
      console.log("animation pace passed")
      Qt.quit()
    }
  }
}
QML
done
pass "appearance: fivefold and tenfold review pace reaches Hyprland and the shell"

# A theme change is instant everywhere: a toggle's knob takes its new color in the same frame as
# the surfaces around it, and still fades when it is switched.
qml_probe 'theme change passed' <<'QML'
import QtQuick
import Quickshell
import qs.Commons
import qs.Island

ShellRoot {
  FloatingWindow {
    implicitWidth: 100
    implicitHeight: 60

    Toggle {
      id: toggle
      tokens: Settings.theme
      checked: true
    }
  }

  Timer {
    interval: 50
    running: Settings.ready
    onTriggered: {
      const knob = toggle.children.find(child => child.radius !== undefined)
      const color = Settings.theme.color
      const swapped = Object.assign({}, color, { island_text: color.island_text_dim, island_text_dim: color.island_text })
      Settings.all = Object.assign({}, Settings.all, { theme: Object.assign({}, Settings.theme, { color: swapped }) })
      if (!Qt.colorEqual(knob.color, swapped.island_text)) { console.error("the knob faded to the new theme"); Qt.exit(1); return }
      toggle.checked = false
      if (Qt.colorEqual(knob.color, swapped.island_text_dim)) { console.error("the knob no longer fades when switched"); Qt.exit(1); return }
      console.log("theme change passed")
      Qt.quit()
    }
  }
}
QML
pass "appearance: a theme change is instant, a switched toggle still fades"

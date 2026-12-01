#!/bin/bash
# Monochrome app icons reach the shell, GTK and Qt, gray in every color, with the accent's folders.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
cleanup() { vm 'fuze config reset appearance.app_icons; fuze config reset appearance.accent' >/dev/null 2>&1 || true; }
trap cleanup EXIT

vm 'fuze config set appearance.accent blue; fuze config set appearance.app_icons mono'
wait_for "'FuzeApps-blue-mono'" 'gsettings get org.gnome.desktop.interface icon-theme' || fail "mono icons: GTK did not receive the monochrome theme"
qt=$(vm 'cat ~/.config/qt6ct/qt6ct.conf ~/.config/qt5ct/qt5ct.conf')
[[ $(grep -c '^icon_theme=FuzeApps-blue-mono$' <<<"$qt") == 2 ]] || fail "mono icons: Qt did not receive the monochrome theme"
theme=/usr/share/icons/FuzeApps-blue-mono/scalable
vm "cmp $theme/places/folder.svg /usr/share/icons/FuzeApps-blue/scalable/places/folder.svg" || fail "mono icons: the folders lost the accent"
colors=$(vm "grep -ohi '#[0-9a-f]\{6\}' $theme/apps/firefox.svg $theme/apps/obsidian.svg | sort -u")
[[ -n $colors ]] || fail "mono icons: no drawing to check"
while read -r color; do
  [[ ${color:1:2} == "${color:3:2}" && ${color:3:2} == "${color:5:2}" ]] || fail "mono icons: a drawing keeps a color: $color"
done <<<"$colors"

qml_probe 'mono probe passed' <<'QML' || fail "mono icons: the shell does not draw the monochrome icons"
import QtQuick
import Quickshell
import qs.Commons

ShellRoot {
  Timer {
    interval: 50
    repeat: true
    running: AppIcons.names.size > 0
    onTriggered: {
      if (AppIcons.source({ id: "firefox", icon: "firefox" }).endsWith("/app-icons-mono/firefox.svg")) {
        console.log("mono probe passed")
        Qt.quit()
      }
    }
  }
}
QML

vm 'fuze config set appearance.app_icons sepia' >/dev/null 2>&1 && fail "mono icons: an unknown value was accepted"
vm 'fuze config reset appearance.app_icons'
wait_for "'FuzeApps-blue-fuze'" 'gsettings get org.gnome.desktop.interface icon-theme' || fail "mono icons: reset did not bring Fuze's red back"
pass "mono icons: shell, GTK and Qt in gray, accent folders kept, validated, reset"

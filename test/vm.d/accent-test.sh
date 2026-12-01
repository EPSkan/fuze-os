#!/bin/bash
# An accent reaches GTK, Qt and offline folder variants, then resets to Fuze's red in either mode.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
cleanup() { vm 'fuze config reset appearance.accent; fuze config reset appearance.mode' >/dev/null 2>&1 || true; }
trap cleanup EXIT
vm 'test ! -e /usr/share/licenses/fuze-app-icons/Reversal-COPYING' || fail "accent: obsolete folder pack remains installed"
for mode in dark light; do
  vm "fuze config set appearance.mode '$mode'"
  for accent in slate blue purple red orange yellow green; do
    vm "fuze config set appearance.accent '$accent'"
    theme=FuzeApps
    [[ $accent == slate ]] || theme+=-$accent
    theme+=-fuze
    wait_for "'$accent'" 'gsettings get org.gnome.desktop.interface accent-color' || fail "accent: GTK did not receive $accent"
    wait_for "'$theme'" 'gsettings get org.gnome.desktop.interface icon-theme' || fail "accent: folders did not follow $accent"
    vm "for name in folder folder-downloads folder-documents folder-pictures folder-videos folder-music user-home; do test -f /usr/share/icons/$theme/scalable/places/\$name.svg || exit 1; done" || fail "accent: missing specialized $accent folder"
    qt=$(vm 'cat ~/.config/qt6ct/qt6ct.conf ~/.config/qt5ct/qt5ct.conf')
    [[ $(grep -c "^icon_theme=$theme$" <<<"$qt") == 2 ]] || fail "accent: Qt did not receive $theme"
    vm 'fuze theme check' >/dev/null || fail "accent: contrast check failed"
  done
  vm 'fuze config reset appearance.accent'
  wait_for "'red'" 'gsettings get org.gnome.desktop.interface accent-color' || fail "accent: reset did not restore Fuze's red"
  wait_for "'FuzeApps-red-fuze'" 'gsettings get org.gnome.desktop.interface icon-theme' || fail "accent: reset did not restore red folders"
done
vm 'fuze config set appearance.accent invalid' >/dev/null 2>&1 && fail "accent: an unknown preset was accepted"
pass "accent: seven offline folder variants, GTK and Qt, both modes, reset and validation"

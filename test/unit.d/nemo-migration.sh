#!/bin/bash
# Nemo replaces Nautilus: Nautilus and Sushi leave, and what the user had given Nautilus (the files
# app, the folders, its place in the dock) goes to Nemo, once.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
calls=()
installed=(nautilus sushi)
files=org.gnome.Nautilus.desktop folders=org.gnome.Nautilus.desktop
pinned='["com.mitchellh.ghostty","org.gnome.Nautilus"]'
# shellcheck disable=SC2032
pacman() { [[ $1 == -Q && " ${installed[*]} " == *" $2 "* ]]; }
sudo() {
  calls+=("sudo $*")
  [[ $* == "pacman -Rns --noconfirm "* ]] && installed=("${installed[@]/${*: -1}}")
  return 0
}
fuze() {
  calls+=("$*")
  case $* in
    "config get apps.files") echo "$files" ;;
    "config reset apps.files") files=nemo.desktop ;;
    "config get dock.pinned --json") echo "$pinned" ;;
    "dock unpin org.gnome.Nautilus") pinned='["com.mitchellh.ghostty","nemo"]' ;;
  esac
}
xdg-mime() {
  if [[ $1 == query ]]; then echo "$folders"; else calls+=("xdg-mime $*"); folders=$2; fi
}
for _attempt in 1 2; do
  source "$ROOT/migrations/1796204488.sh" >/dev/null
done
changes=$(printf '%s\n' "${calls[@]}" | grep -v -e '^config get' -e '^sudo pacman -S ' -e '^sudo rm ')
expected='sudo pacman -Rns --noconfirm nautilus
sudo pacman -Rns --noconfirm sushi
config reset apps.files
xdg-mime default nemo.desktop inode/directory
dock move nemo 1
dock unpin org.gnome.Nautilus'
[[ $changes == "$expected" ]] || fail "nemo migration: Nautilus's place not given to Nemo once" "$changes"
[[ " ${calls[*]} " == *" sudo pacman -S --needed --noconfirm nemo cinnamon-translations "* ]] ||
  fail "nemo migration: Nemo not installed" "${calls[*]}"
pass "nemo migration: Nautilus and Sushi gone, the files app, the folders and the dock go to Nemo, once"

#!/bin/bash
# Discord and Spotify leave the base: what a machine has stays, through the catalog, and the web
# apps' package goes once its entries are the user's.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
calls=()
installed=(fuze-webapps)
# shellcheck disable=SC2032
pacman() {
  case $1 in
    -Q) [[ " ${installed[*]} " == *" $2 "* ]] ;;
    *) return 1 ;;
  esac
}
sudo() {
  calls+=("sudo $*")
  [[ $* == "pacman -Rns --noconfirm fuze-webapps" ]] && installed=()
}
fuze() { calls+=("$*"); }
for _attempt in 1 2; do
  source "$ROOT/migrations/1791947419.sh" >/dev/null
done
expected=("apps install discord" "apps install spotify-launcher" "sudo pacman -Rns --noconfirm fuze-webapps")
[[ ${calls[*]} == "${expected[*]}" ]] || fail "optional apps migration: web apps" "${calls[*]}"

calls=()
installed=(discord spotify-launcher)
source "$ROOT/migrations/1791947419.sh" >/dev/null
[[ ${calls[*]} == "apps install discord apps install spotify-launcher" ]] ||
  fail "optional apps migration: packaged apps" "${calls[*]}"
pass "optional apps migration: installed apps stay, with their pads, the web apps' package goes"

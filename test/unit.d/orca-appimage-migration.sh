#!/bin/bash
# Where the orca-ide package was installed, Orca comes as its self-updating AppImage, once.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export XDG_DATA_HOME=$scratch/data
installs=0
pacman() { [[ $* == "-Q orca-ide" ]]; }
fuze() {
  [[ $* == "apps install orca-ide" ]] || return 1
  installs=$((installs + 1))
  mkdir -p "$XDG_DATA_HOME/fuze/apps" && touch "$XDG_DATA_HOME/fuze/apps/orca-ide.AppImage"
}
for _attempt in 1 2; do
  source "$ROOT/migrations/1791647567.sh"
done
(( installs == 1 )) || fail "orca migration: installed $installs times"
pacman() { return 1; }
rm -rf "$XDG_DATA_HOME"
source "$ROOT/migrations/1791647567.sh"
(( installs == 1 )) || fail "orca migration: installed without the package"
pass "orca migration: AppImage installed once where the package was, never elsewhere"

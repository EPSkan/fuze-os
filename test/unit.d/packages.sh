#!/bin/bash
# Every package the lists install exists in the repositories of its architecture: a name that
# drifts (renamed, dropped, x86_64 only) breaks installs, so it breaks the commit instead.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
source "$ROOT/packaging/lists.sh"

if ! command -v pacman >/dev/null; then
  in_build_machine "${BASH_SOURCE[0]}"
fi

# The names a list asks for that are not in `available` (one name per line).
missing() {
  local arch=$1 available=$2 lists=("$ROOT/packaging/packages.common" "$ROOT/packaging/packages.installer")
  [[ -f $ROOT/packaging/packages.$arch ]] && lists+=("$ROOT/packaging/packages.$arch")
  [[ -f $ROOT/packaging/packages.native.$arch ]] && lists+=("$ROOT/packaging/packages.native.$arch")
  read_list "${lists[@]}" | sort -u | comm -23 - <(sort -u <<<"$available")
}

# This machine's own architecture, from its synced databases, plus what tools/package builds into
# the fuze repository (packaging/*/PKGBUILD: Ghostty for aarch64).
arch=$(uname -m)
built=$(sed -n 's/^pkgname=(\?\([^)]*\))\?$/\1/p' "$ROOT"/packaging/*/PKGBUILD | tr ' ' '\n')
gone=$(missing "$arch" "$(pacman -Slq; echo "$built")")
[[ -z $gone ]] || fail "packages: not in the $arch repositories:" "$gone"

# x86_64 has no build machine: read its repository databases straight from the Arch mirror,
# kept in build/ and downloaded again only when they changed.
checked=$arch
if [[ $arch != x86_64 ]]; then
  dir=$ROOT/build/x86_64-db
  mkdir -p "$dir"
  names=""
  for repo in core extra multilib; do
    db=$dir/$repo.db newer=()
    [[ -f $db ]] && newer=(-z "$db")
    curl -fsSL --max-time 60 "${newer[@]}" -o "$db.new" "https://geo.mirror.pkgbuild.com/$repo/os/x86_64/$repo.db" || true
    [[ -s $db.new ]] && mv "$db.new" "$db"
    rm -f "$db.new"
    [[ -f $db ]] || { skip "packages: x86_64 databases unreachable, $arch checked only"; exit 0; }
    names+=$(bsdtar -xOf "$db" '*/desc' | awk 'previous == "%NAME%" { print } { previous = $0 }')$'\n'
  done
  # Packages of ours built for any architecture (arch=(any)) or for x86_64 (official binaries we
  # repackage, Brave and Orca) serve x86_64 too.
  any=$(grep -lE '^arch=\((.* )?(any|x86_64)( .*)?\)' "$ROOT"/packaging/*/PKGBUILD | xargs -r sed -n 's/^pkgname=(\?\([^)]*\))\?$/\1/p' | tr ' ' '\n')
  gone=$(missing x86_64 "$names"$'\n'"$any")
  [[ -z $gone ]] || fail "packages: not in the x86_64 repositories:" "$gone"
  checked+=" and x86_64"
fi
pass "packages: every listed package exists for $checked"

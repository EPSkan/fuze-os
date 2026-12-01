#!/bin/bash
# Every surface shares the installed brand artwork, rather than owning a copy.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

for asset in fuze-logo.svg fuze-head.svg; do
  canonical=rootfs/usr/share/fuze/brand/$asset
  [[ -s $ROOT/$canonical ]] || fail "brand: missing canonical $asset"
  while IFS= read -r file; do
    [[ -f $ROOT/$file ]] || continue
    [[ $file == "$canonical" ]] || fail "brand: duplicate artwork $file"
  done < <(repo_files "*$asset")
done
# Settings draws the logo through its one component, in the mode's brand red.
hits=$(git -C "$ROOT" grep --untracked -n 'fuze-logo' -- 'settings/src/*.rs' ':!settings/src/brand.rs') || true
[[ -z $hits ]] || fail "brand: Settings reads the logo outside settings/src/brand.rs" "$hits"
pass "brand: one canonical source for each form of the logo, one reader in Settings"

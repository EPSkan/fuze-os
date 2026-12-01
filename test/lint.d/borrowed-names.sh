#!/bin/bash
# Fonts ship only under a redistributable license: Apple's system fonts are for Apple-platform
# mockups only. Themes are drawn for this project: no community palette by name.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

paths=('themes/*' 'shell/*' 'rootfs/*' 'packaging/*')
refuse() {
  local hits
  hits=$(repo_files "${paths[@]}" | grep -iE "$2" || true; repo_grep -niE "$2" -- "${paths[@]}")
  [[ -z $hits ]] || fail "$1" "$hits"
}
refuse "Apple font referenced (not redistributable)" 'SF[ -]?Pro|SF[ -]?Mono|SF[ -]?Compact|New ?York|San Francisco'
refuse "community palette referenced" 'catppuccin|mocha|latte|frappe|macchiato|(^|[^[:alnum:]])nord([^[:alnum:]]|$)|gruvbox|tokyo.?night|rose.?pine|kanagawa|everforest|dracula|solarized|onedark|one.?dark|flexoki|monokai'
pass "borrowed names: no Apple system font, no community palette"

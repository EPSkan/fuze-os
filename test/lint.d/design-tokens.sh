#!/bin/bash
# Colors live only in themes/. Code reads tokens, never literals.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

# A literal is a hex color or a color function given numbers, not a call taking a token.
pattern='#[0-9a-fA-F]{6}([0-9a-fA-F]{2})?\b|\brgba?\(\s*[0-9]|\brgba?\([0-9a-fA-F]{6,8}\)|Qt\.rgba\(|Qt\.hsla?\('
hits=""
while IFS= read -r file; do
  # cli/ parses and checks colors, its tests need literal ones. Its code that writes app styles
  # (appearance.rs) is checked up to its tests; what it writes is checked by a cli test.
  case $file in themes/* | docs/* | test/* | *.md) continue ;; esac
  # A wallpaper's drawing is a picture, as its JPEG is, and so is Didier, the default account
  # picture: their colors are not the interface's.
  [[ $file == rootfs/usr/share/fuze/wallpapers/*.svg || $file == rootfs/usr/share/fuze/brand/didier.svg ]] && continue
  [[ $file == cli/* && $file != cli/src/appearance.rs ]] && continue
  [[ -f $ROOT/$file ]] || continue
  found=$(LC_ALL=C sed '/^#\[cfg(test)\]/,$d' "$ROOT/$file" | grep -InE "$pattern" | sed "s|^|$file:|") || true
  [[ -n $found ]] && hits+="$found"$'\n'
done < <(repo_files .)

[[ -z $hits ]] || fail "color literal outside themes/ (use a theme token)" "$hits"
pass "design tokens: no color literal outside themes/"

#!/bin/bash
# Font fallback must contain the requested glyph, not merely return an installed font.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

for point in 0639 0915 3042 6f22; do
  charset=$(vm "fc-match -f '%{charset}' ':charset=$point'")
  found=false
  for range in $charset; do
    first=${range%-*}
    last=${range#*-}
    if (( 16#$first <= 16#$point && 16#$point <= 16#$last )); then
      found=true
      break
    fi
  done
  [[ $found == true ]] || fail "i18n fonts: no fallback contains U+$point"
done
pass "i18n fonts: Arabic, Devanagari, Japanese and Han glyphs available"

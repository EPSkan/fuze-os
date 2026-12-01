#!/bin/bash
# An item centred by anchors lands on a whole pixel. In a file that animates a size, what it sits
# in grows by fractions of a pixel each frame while it steps a pixel at a time: it shakes, and ends
# up to half a pixel off centre (the dock's glyphs, the island's sliders). There, every centred
# item says how it lands: `anchors.alignWhenCentered: false` to follow the growth smoothly, `true`
# (text that must stay sharp at rest) on purpose.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=""
while IFS= read -r file; do
  [[ -f $ROOT/$file ]] || continue
  grep -qE 'Behavior on (width|height|size|implicitWidth|implicitHeight)\b' "$ROOT/$file" || continue
  found=$(awk -v file="$file" '
    {
      line = $0
      sub(/\/\/.*/, "", line)
      if (line ~ /anchors\.(centerIn|verticalCenter|horizontalCenter)[ :]/) centred[depth] = centred[depth] ? centred[depth] : NR
      if (line ~ /anchors\.alignWhenCentered:/) said[depth] = 1
      n = length(line)
      for (i = 1; i <= n; i++) {
        c = substr(line, i, 1)
        if (c == "{") { depth++; centred[depth] = 0; said[depth] = 0 }
        if (c == "}") {
          if (centred[depth] && !said[depth]) print file ":" centred[depth]
          depth--
        }
      }
    }' "$ROOT/$file")
  [[ -n $found ]] && hits+="$found"$'\n'
done < <(repo_files 'shell/*.qml')

[[ -z $hits ]] || fail "centred in a file that animates a size, without anchors.alignWhenCentered" "$hits"
pass "centred growth: every centred item in a growing layout says how it lands"

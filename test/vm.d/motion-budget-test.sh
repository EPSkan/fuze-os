#!/bin/bash
# Hyprland's most frequent animations fit the motion budget at the designed pace: switching
# workspaces, showing a pad, a border changing colour, a window closing and a shell surface fading.
# A window closing eases out.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

BUDGET_MS=300
pace=$(vm 'fuze config get theme.animation.pace')
# A leaf left unset (the border) runs as global.
over=$(vm 'hyprctl animations -j' | jq -r --argjson pace "$pace" --argjson budget "$BUDGET_MS" '
  (.[0] | map({ (.name): . }) | add) as $leaf
  | (.[1] | map({ (.name): . }) | add) as $curve
  | [("workspaces", "specialWorkspace", "border", "windowsOut", "layers")
      | . as $name | ($leaf[$name] | if .overridden then . else $leaf.global end).speed * 100 / $pace
      | select(. > $budget) | "\($name) takes \(.) ms"]
    + [$curve[$leaf.windowsOut.bezier] | select(.Y0 <= .X0) | "a window closing does not ease out"]
  | .[]')
[[ -z $over ]] || fail "motion budget: $over"
pass "motion budget: workspaces, pads, borders, closing windows and shell surfaces within ${BUDGET_MS} ms, closing eases out"

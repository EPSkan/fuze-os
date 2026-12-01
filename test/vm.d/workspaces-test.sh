#!/bin/bash
# Super+number is the Nth workspace of the focused screen, by position as the bar's drops: two
# screens each keep their own "2", and a screen holding workspaces handed over by another (their
# ids outside its range) still reaches them.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

first=$(vm 'hyprctl monitors -j | jq -r ".[0].name"')
# Super+2 leaves the first screen on another workspace: it goes back to its own at the end.
start=$(vm 'hyprctl monitors -j | jq -r ".[0].activeWorkspace.id"')
cleanup() { vm "hyprctl output remove FUZE-WS >/dev/null 2>&1; hyprctl dispatch 'hl.dsp.focus({ workspace = $start })' >/dev/null" || true; }
trap cleanup EXIT

vm 'hyprctl output create headless FUZE-WS >/dev/null'
wait_for 2 'hyprctl monitors -j | jq length' || fail "workspaces: second screen did not appear"
active_on() { echo "hyprctl monitors -j | jq -r '.[] | select(.name == \"$1\") | .activeWorkspace.id'"; }
# What Super+2 should reach on a screen: id screen id x 10 + 2 once the screen's own range goes
# that far, else a workspace handed over from another screen, else that id if free, else the
# first free id after the screen's last.
second_of() {
  local base
  base=$(( $(vm "hyprctl monitors -j | jq -r '.[] | select(.name == \"$1\") | .id'") * 10 ))
  vm "hyprctl workspaces -j | jq -r --arg screen '$1' --argjson base $base '
    ([.[] | select(.id > 0) | .id]) as \$taken
    | ([.[] | select(.id > 0 and .monitor == \$screen) | .id]) as \$mine
    | ([\$mine[] | select(. > \$base and . <= \$base + 9) - \$base] | max // 0) as \$last
    | ([\$mine[] | select(. <= \$base or . > \$base + 9)] | sort) as \$foreign
    | if \$last >= 2 then \$base + 2
      elif \$foreign[2 - \$last - 1] then \$foreign[2 - \$last - 1]
      elif (\$taken | index(\$base + 2) | not) then \$base + 2
      else [range(\$base + \$last + 1; 1000)] | map(select(. as \$id | \$taken | index(\$id) | not)) | .[0] end'"
}

vm "hyprctl dispatch 'hl.dsp.focus({ monitor = \"$first\" })' >/dev/null"
expected=$(second_of "$first")
key meta_l 2
wait_for "$expected" "$(active_on "$first")" || fail "workspaces: Super+2 on the first screen"

vm "hyprctl dispatch 'hl.dsp.focus({ monitor = \"FUZE-WS\" })' >/dev/null"
second=$(second_of FUZE-WS)
key meta_l 2
wait_for "$second" "$(active_on FUZE-WS)" || fail "workspaces: Super+2 on the second screen"
wait_for "$expected" "$(active_on "$first")" || fail "workspaces: the first screen lost its workspace"
pass "workspaces: each screen reaches its own workspaces by number"

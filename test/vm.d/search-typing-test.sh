#!/bin/bash
# Typing a search shows its results at once, slowed animations or not: no row waits its turn.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

mode='fuze-shell ipc call island mode'
cleanup() { vm 'fuze-shell ipc call launcher close; fuze config reset theme.animation.pace; fuze config reset appearance.mode' >/dev/null 2>&1 || true; }
trap cleanup EXIT

# Dark: the names are then the only light pixels of the island.
vm 'fuze config set theme.animation.pace 5; fuze config set appearance.mode dark'
vm 'fuze-shell ipc call launcher close'
wait_for idle "$mode" || fail "search typing: not resting at start"
read -r x y width < <(vm "hyprctl monitors -j | jq -r '.[] | select(.focused) | \"\(.x) \(.y) \((.width / .scale) | floor)\"'")
read -r padding gap field home body < <(vm "fuze config export | jq -r '.theme | [.island.padding, .island.gap, .island.height, .island.home_width, .font.px.body] | map(floor) | @tsv'")
vm 'fuze-shell ipc call launcher toggle'
wait_for home "$mode" || fail "search typing: the island did not open"
sleep 3
key e
# The sixth row (Spotlight.qml: rows 3.5 names tall under half a name of padding, under the
# panel's field), from its mark to the start of its name.
left=$(( x + width / 2 - home / 2 + body ))
top=$(( y + padding / 2 + gap / 2 + field + body / 2 + 5 * body * 7 / 2 ))
lit=$(vm "grim -g '$left,$top 200x$(( body * 3 ))' -t ppm - | tail -c $(( 200 * body * 3 * 3 )) | od -An -v -tu1 | awk '{ for (i = 1; i <= NF; i++) { rgb[n % 3] = \$i; n++; if (n % 3 == 0 && rgb[0] + rgb[1] + rgb[2] > 450) count++ } } END { print count + 0 }'")
(( lit >= 20 )) || fail "search typing: the sixth result was not on screen right after typing ($lit lit pixels)"
pass "search typing: the sixth result shows right after the key ($lit lit pixels)"

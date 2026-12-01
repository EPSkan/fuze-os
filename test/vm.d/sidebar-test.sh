#!/bin/bash
# A real Files sidebar keeps its opaque theme color, distinct from the glass in both modes.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
cleanup() { vm 'nautilus -q; fuze config reset appearance.mode' >/dev/null 2>&1 || true; }
trap cleanup EXIT
vm 'nautilus -q; nohup nautilus --new-window >/tmp/fuze-sidebar-test.log 2>&1 &'
wait_for 1 "$(count_of org.gnome.Nautilus)" || fail "sidebar: Files did not open"
shown=$(vm 'hyprctl monitors -j | jq -r ".[0].specialWorkspace.name"')
[[ $shown == special:files ]] || vm 'hyprctl dispatch '\''hl.dsp.workspace.toggle_special("files")'\''' >/dev/null
vm 'hyprctl dispatch '\''hl.dsp.focus({window="class:org.gnome.Nautilus"})'\''' >/dev/null
read -r x y width height < <(vm 'hyprctl activewindow -j | jq -r "[.at[0], .at[1], .size[0], .size[1]] | @tsv"')
pixel="grim -g '$(( x + 60 )),$(( y + height * 3 / 4 )) 1x1' -t ppm - | tail -c 3 | od -An -v -tu1 | xargs"
for mode in dark light; do
  vm "fuze config set appearance.mode '$mode'"
  hex=$(vm 'fuze config export | jq -r .theme.color.sidebar')
  expected=$(printf '%d %d %d' "0x${hex:1:2}" "0x${hex:3:2}" "0x${hex:5:2}")
  wait_for "$expected" "$pixel" || fail "sidebar: $mode sidebar is not opaque"
  content="grim -g '$(( x + width - 60 )),$(( y + height * 3 / 4 )) 1x1' -t ppm - | tail -c 3 | od -An -v -tu1 | xargs"
  wait_for true "[[ \$( $content ) != '$expected' ]] && echo true" || fail "sidebar: content and sidebar have the same $mode background"
done
pass "sidebar: opaque and distinct from the glass, rendered in dark and light"

#!/bin/bash
# Dragging the volume slider of Settings sets the volume once, where the drag stops.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

scratch=$(vm 'mktemp -d')
cleanup() {
  vm "pkill -x fuze-settings || true; rm -rf '$scratch'" >/dev/null
}
trap cleanup EXIT
vm "cat > '$scratch/fuze' <<'SH'
#!/bin/bash
echo \"\$*\" >> \"\$(dirname \"\$0\")/calls\"
[[ \"\$1 \$2\" == 'sound volume' ]] || exec /usr/bin/fuze \"\$@\"
SH
chmod +x '$scratch/fuze'"

vm "pkill -x fuze-settings || true; nohup env PATH='$scratch':\"\$PATH\" fuze-settings sound > '$scratch/window.log' 2>&1 &"
wait_for yes "grep -q '^sound list' '$scratch/calls' && echo yes || true" 60 || fail "sound volume: no Sound page"
sleep 1
read -r x y width < <(vm 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.Settings\") | [.at[0], .at[1], .size[0]] | @tsv"')
"$ROOT/tools/vm" drag $(( x + width - 300 )) $(( y + 192 )) $(( x + width - 150 )) $(( y + 192 ))
sleep 1
calls=$(vm "grep '^sound volume' '$scratch/calls' || true")
[[ -n $calls && $(wc -l <<<"$calls") -eq 1 ]] || fail "sound volume: a drag did not set the volume once" "$calls"
pass "sound volume: one drag, one change of volume"

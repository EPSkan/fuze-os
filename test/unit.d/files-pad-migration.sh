#!/bin/bash
# The Files pad leaves the user's pads, their other pads kept; without it, nothing changes.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo
build_fuze
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export HOME=$scratch XDG_CONFIG_HOME=$scratch/.config FUZE_PATH=$ROOT/rootfs/usr/share/fuze
export PATH=$CARGO_TARGET_DIR/debug:$PATH
unset HYPRLAND_INSTANCE_SIGNATURE
pads=$XDG_CONFIG_HOME/fuze/scratchpads.toml
mkdir -p "${pads%/*}"
cat > "$pads" <<'TOML'
[[pads]]
name = "files"
app = "org.gnome.Nautilus"
class = "org.gnome.Nautilus"
multi = true

[[pads]]
name = "notes"
app = "org.gnome.TextEditor"
class = "org.gnome.TextEditor"
TOML
for _attempt in 1 2; do
  source "$ROOT/migrations/1791904545.sh"
done
! grep -q Nautilus "$pads" || fail "files pad migration: the Files pad stayed" "$(cat "$pads")"
grep -q 'name = "notes"' "$pads" || fail "files pad migration: another pad was lost" "$(cat "$pads")"
rm "$pads"
source "$ROOT/migrations/1791904545.sh"
[[ ! -e $pads ]] || fail "files pad migration: wrote pads the user never set" "$(cat "$pads")"
pass "files pad migration: Files removed twice, other pads kept, defaults left alone"

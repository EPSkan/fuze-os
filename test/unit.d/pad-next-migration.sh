#!/bin/bash
# The removed next pad shortcut leaves the user's bindings, their other shortcuts and comments kept.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo
build_fuze
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export HOME=$scratch XDG_CONFIG_HOME=$scratch/.config FUZE_PATH=$ROOT/rootfs/usr/share/fuze
export PATH=$CARGO_TARGET_DIR/debug:$PATH
unset HYPRLAND_INSTANCE_SIGNATURE
mkdir -p "$XDG_CONFIG_HOME/fuze"
cat > "$scratch/expected" <<'TOML'
# My terminal.
terminal = "SUPER + T"
TOML
cp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/bindings.toml"
echo 'pad_next = "SUPER + SHIFT + Q"' >> "$XDG_CONFIG_HOME/fuze/bindings.toml"
for _attempt in 1 2; do
  source "$ROOT/migrations/1791638134.sh"
  cmp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/bindings.toml" || fail "pad next: migration changed another shortcut"
done
pass "pad next migration: shortcut removed twice, other shortcuts preserved"

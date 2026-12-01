#!/bin/bash
# Removing obsolete app glyphs must preserve unrelated theme overrides and comments.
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
# Keep my animation speed.
[animation]
pace = 2.0
TOML
cp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/theme.toml"
cat >> "$XDG_CONFIG_HOME/fuze/theme.toml" <<'TOML'
[app_icons]
"org.gnome.Nautilus" = "folder"
"be.fuze.Settings" = "cog"
TOML
for _attempt in 1 2; do
  source "$ROOT/migrations/1791392739.sh"
  cmp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/theme.toml" || fail "app icons: migration changed another override"
done
pass "app icons: obsolete glyph overrides removed twice, other settings preserved"

#!/bin/bash
# A wallpaper left empty for the logo goes back to the default picture; every other choice stays.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo
export CARGO_TARGET_DIR=$ROOT/target/cargo
(cd "$ROOT/cli" && cargo build -q)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export HOME=$scratch XDG_CONFIG_HOME=$scratch/.config FUZE_PATH=$ROOT/rootfs/usr/share/fuze
export PATH=$CARGO_TARGET_DIR/debug:$PATH
unset HYPRLAND_INSTANCE_SIGNATURE
mkdir -p "$XDG_CONFIG_HOME/fuze"
cat > "$scratch/expected" <<'TOML'
# My night picture.
wallpaper_dark = "/w/night.jpg"
accent = "purple"
TOML
cat > "$XDG_CONFIG_HOME/fuze/appearance.toml" <<'TOML'
wallpaper = ""
# My night picture.
wallpaper_dark = "/w/night.jpg"
accent = "purple"
TOML
for _attempt in 1 2; do
  source "$ROOT/migrations/1791477229.sh"
  cmp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/appearance.toml" || fail "wallpaper: migration changed another setting"
  [[ $(fuze config get appearance.wallpaper) == 3-le-pc ]] || fail "wallpaper: the logo was not replaced by the default picture"
done
pass "wallpaper: empty choice reset twice to the default picture, other settings preserved"

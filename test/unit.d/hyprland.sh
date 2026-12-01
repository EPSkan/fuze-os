#!/bin/bash
# The shipped Hyprland config loads with the shipped settings: real fuze binary, real Hyprland parser.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo Hyprland

build_fuze || fail "hyprland: fuze does not build"

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
"$ROOT/packaging/stage" "$scratch/root" "$CARGO_TARGET_DIR/debug/fuze"

version=$(source "$ROOT/packaging/hyprland/PKGBUILD"; echo "$pkgver-$pkgrel")
for name in fuze-hyprland fuze-hyprbars; do
  archives=("$ROOT/build/repo/$name-$version-$(uname -m)".pkg.tar.*)
  [[ -f ${archives[0]} ]] || "$ROOT/tools/package" >/dev/null
  archives=("$ROOT/build/repo/$name-$version-$(uname -m)".pkg.tar.*)
  bsdtar -xf "${archives[0]}" -C "$scratch/root"
done
export FUZE_PATH=$scratch/root/usr/share/fuze
export PATH=$scratch/root/usr/bin:$PATH
# Hyprland refuses to start, even to verify, without a runtime directory (a container has none).
export HOME=$scratch/home XDG_CONFIG_HOME=$scratch/home/.config XDG_RUNTIME_DIR=$scratch/run
mkdir -p "$XDG_CONFIG_HOME"
mkdir -m 700 "$XDG_RUNTIME_DIR"

cd "$scratch"
output=$(Hyprland --verify-config --config "$FUZE_PATH/hypr/hyprland.lua" 2>&1) || fail "hyprland: config rejected" "$output"
[[ $output == *"config ok"* ]] || fail "hyprland: no verdict from --verify-config" "$output"
pass "hyprland: shipped config verified"

# Every option Fuze ships exists in Hyprland.
stubs=$scratch/root/usr/share/hypr/stubs/hl.meta.lua
config_keys=$(awk '/^---@alias HL.ConfigKey/{on=1; next} on && /^---\| "/{print; next} on{exit}' "$stubs" | cut -d'"' -f2 | sort)
[[ -n $config_keys ]] || fail "hyprland: no options read from $stubs"
shipped=$(python3 -c '
import sys, tomllib
def walk(table, path=""):
    for key, value in table.items():
        if isinstance(value, dict):
            yield from walk(value, path + key + ".")
        else:
            yield path + key
print("\n".join(sorted(walk(tomllib.load(open(sys.argv[1], "rb"))))))
' "$ROOT/rootfs/usr/share/fuze/config/hyprland.toml")
unknown=$(comm -13 <(echo "$config_keys") <(echo "$shipped"))
[[ -z $unknown ]] || fail "hyprland: hyprland.toml sets options Hyprland does not have" "$unknown"
pass "hyprland: every shipped option exists"

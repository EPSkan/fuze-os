#!/bin/bash
# The Settings app: formatting, lints, unit tests, and every row it shows is a real setting.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

# It links GTK4 and libadwaita: run where they are (the build machine), skip where they are not.
if ! pkg-config --exists libadwaita-1 2>/dev/null; then
  in_build_machine "${BASH_SOURCE[0]}"
fi

export CARGO_TARGET_DIR=$ROOT/target/cargo-settings
cd "$ROOT/settings"
output=$(cargo fmt --check 2>&1 && cargo clippy -q --all-targets -- -D warnings 2>&1 && cargo test -q 2>&1) || fail "settings" "$output"

(build_fuze) || fail "settings: fuze does not build"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
"$ROOT/packaging/stage" "$scratch/root" "$ROOT/target/cargo/debug/fuze"
export FUZE_PATH=$scratch/root/usr/share/fuze XDG_CONFIG_HOME=$scratch/config
fuze=$scratch/root/usr/bin/fuze
while read -r key; do
  value=$("$fuze" config get "$key" 2>/dev/null) || fail "settings: the app shows '$key', which is not a shipped setting"
  # Storing the default again goes through fuze's rules: a default they refuse fails here.
  error=$("$fuze" config set "$key" "$value" 2>&1) || fail "settings: the default of $key breaks its rule: $error"
done < <(cargo run -q -- --list-keys)
pass "settings: fmt, clippy, tests, every row is a shipped setting with a default its rule accepts"

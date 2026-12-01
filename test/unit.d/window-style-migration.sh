#!/bin/bash
# Removing the old button-side override must preserve an explicitly chosen style.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo
build_fuze
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export HOME=$scratch XDG_CONFIG_HOME=$scratch/.config FUZE_PATH=$ROOT/rootfs/usr/share/fuze
unset HYPRLAND_INSTANCE_SIGNATURE
mkdir -p "$XDG_CONFIG_HOME/fuze" "$scratch/bin"
cat > "$scratch/bin/fuze" <<'STUB'
#!/bin/bash
if [[ $* == appearance ]]; then
  echo applied >> "$HOME/applied"
else
  exec "$CARGO_TARGET_DIR/debug/fuze" "$@"
fi
STUB
chmod +x "$scratch/bin/fuze"
export PATH=$scratch/bin:$PATH
cat > "$scratch/expected" <<'TOML'
# My chosen window style.
[window]
decoration = "windows11"
control_style = "colored"
TOML
cp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/theme.toml"
echo 'controls = "left"' >> "$XDG_CONFIG_HOME/fuze/theme.toml"
for _attempt in 1 2; do
  source "$ROOT/migrations/1791396000.sh"
  cmp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/theme.toml" || fail "window style: migration changed another setting"
done
[[ $(wc -l < "$HOME/applied") -eq 2 ]] || fail "window style: migration did not apply the appearance"
for _attempt in 1 2; do
  source "$ROOT/migrations/1791397726.sh"
  cmp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/theme.toml" || fail "classic button: migration changed another setting"
done
[[ $(wc -l < "$HOME/applied") -eq 4 ]] || fail "classic button: migration did not reapply the appearance"
for _attempt in 1 2; do
  source "$ROOT/migrations/1791401268.sh"
  cmp "$scratch/expected" "$XDG_CONFIG_HOME/fuze/theme.toml" || fail "vector buttons: migration changed another setting"
done
[[ $(wc -l < "$HOME/applied") -eq 6 ]] || fail "vector buttons: migration did not reapply the appearance"
pass "window style: old side removed twice, explicit style and comments preserved"

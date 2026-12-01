#!/bin/bash
# Catalog coverage includes all owned surfaces, so additions and removals cannot leave text behind.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

if ! pkg-config --exists libadwaita-1 2>/dev/null; then
  in_build_machine "${BASH_SOURCE[0]}"
fi
need_tools node
build_fuze || fail "i18n: the command does not build"
(cd "$ROOT/settings" && CARGO_TARGET_DIR=$ROOT/target/cargo-settings cargo build -q) || fail "i18n: the Settings app does not build"

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$scratch
"$ROOT/target/cargo/debug/fuze" --list-strings >"$scratch/cli"
"$ROOT/target/cargo-settings/debug/fuze-settings" --list-strings >"$scratch/settings"
output=$(node "$ROOT/test/unit.d/i18n.js" "$ROOT" "$scratch/cli" "$scratch/settings" 2>&1) || fail "i18n" "$output"
pass "i18n: $output"

command=$ROOT/target/cargo/debug/fuze
"$command" system languages > "$scratch/languages"
export LC_ALL="" LC_MESSAGES="" LANG=fr_BE.UTF-8
[[ $("$command" i18n catalog | node -pe 'JSON.parse(require("fs").readFileSync(0)).language') == fr ]] || fail "i18n: regional language lookup"
[[ $("$command" i18n tr "Search") == "Rechercher" ]] || fail "i18n: French command translation"
# Fuze speaks few languages yet: the others fall back to English without a word on the terminal,
# which the installer draws on.
[[ $(LANG=de_DE.UTF-8 "$command" i18n tr "Search" 2> "$scratch/error") == "Search" && ! -s "$scratch/error" ]] ||
  fail "i18n: a language without a catalog must fall back to English quietly" "$(cat "$scratch/error")"
if "$command" --unknown > "$scratch/error" 2>&1; then
  fail "i18n: an unknown argument was accepted"
fi
grep -q "Argument inconnu « --unknown »" "$scratch/error" || fail "i18n: parser errors bypass the catalog"
"$command" config set datetime.language en
[[ $("$command" i18n catalog | node -pe 'JSON.parse(require("fs").readFileSync(0)).language') == en ]] || fail "i18n: explicit language must override session locale"
if "$command" config set datetime.language unavailable > "$scratch/error" 2>&1; then
  fail "i18n: an unavailable language was accepted"
fi
"$command" config set datetime.language system
[[ $("$command" i18n catalog | node -pe 'JSON.parse(require("fs").readFileSync(0)).language') == fr ]] || fail "i18n: system language was not restored"
printf 'language = 42\n' > "$scratch/fuze/datetime.toml"
"$command" i18n catalog > "$scratch/catalog" 2> "$scratch/error"
grep -q 'interface language must be text' "$scratch/error" || fail "i18n: invalid manual language data was ignored silently"
"$command" config set datetime.language system 2> "$scratch/error"
source "$ROOT/rootfs/usr/share/fuze/i18n.sh"
PATH="$ROOT/target/cargo/debug:$PATH"
for locale in unavailable $'fr_FR.UTF-8\nen_US.UTF-8'; do
  if bash "$ROOT/rootfs/usr/lib/fuze/fuze-root" locale "$locale" > "$scratch/error" 2>&1; then
    fail "i18n: the privileged helper accepted an unsupported regional format"
  fi
done
[[ $(fuze_tr "Sound  {level} %" "level={private}") == "Son  {private} %" ]] || fail "i18n: installer parameters are not preserved"
pass "i18n: shared runtime, explicit choice, variants and installer rendering"
[[ $(PATH=/nonexistent fuze_tr "Sound  {level} %" "level={private}") == "Sound  {private} %" ]] || fail "i18n: bootstrap rendering changes user data"
mkdir -p "$scratch/share/i18n" "$scratch/share/config"
cp "$FUZE_PATH/config/datetime.toml" "$scratch/share/config/"
node - "$FUZE_PATH/i18n/fr.json" "$scratch/share/i18n/ja.json" <<'JS'
const fs = require("fs")
const catalog = JSON.parse(fs.readFileSync(process.argv[2]))
catalog.$meta = { code: "ja", name: "日本語", direction: "ltr", plural: {} }
for (const [text, value] of Object.entries(catalog)) {
  if (text !== "$meta" && typeof value === "object") catalog[text] = { other: value.other }
}
fs.writeFileSync(process.argv[3], JSON.stringify(catalog))
JS
LANG=C FUZE_PATH=$scratch/share "$command" config set datetime.language ja
[[ $(FUZE_PATH=$scratch/share "$command" i18n catalog | node -pe 'JSON.parse(require("fs").readFileSync(0)).language') == ja ]] || fail "i18n: a new catalog needs changes to the code"
FUZE_PATH=$scratch/share "$command" config set datetime.language system
pass "i18n: English bootstrap and automatic catalog discovery"

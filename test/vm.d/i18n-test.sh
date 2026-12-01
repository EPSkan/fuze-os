#!/bin/bash
# Interface choices reach fresh processes without changing regional formats; RTL is catalog data.

# shellcheck disable=SC2016  # Remote command variables expand in the guest.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

previous=$(vm 'fuze config get datetime.language')
printf -v previous_arg '%q' "$previous"
was_set=$(vm 'if [[ -f ~/.config/fuze/datetime.toml ]] && grep -Eq "^[[:space:]]*language[[:space:]]*=" ~/.config/fuze/datetime.toml; then echo yes; else echo no; fi')
region=$(vm 'fuze system locales | jq -r .locale')
before=$(addresses be.fuze.Settings)
fixture=zz-i18n-test
outputs=$(vm 'hyprctl monitors -j | jq length')
vm '[[ ! -f $FUZE_PATH/i18n/zz-i18n-test.json ]]' || fail "i18n: a fixture already exists"
cleanup() {
  close_new be.fuze.Settings "$before"
  [[ -z ${settings_pid:-} ]] || vm "kill $settings_pid 2>/dev/null || true"
  if [[ $was_set == yes ]]; then
    vm "fuze config set datetime.language $previous_arg"
  else
    vm 'fuze config reset datetime.language'
  fi
  vm 'sudo rm -f "$FUZE_PATH/i18n/zz-i18n-test.json"; systemctl --user restart fuze-shell'
}
trap cleanup EXIT

render_settings() {
  vm 'nohup fuze-settings language >/tmp/fuze-i18n-settings.log 2>&1 &'
  wait_for "$2" 'hyprctl clients -j | jq -r "[.[] | select(.class == \"be.fuze.Settings\")][-1].title // \"\""' || fail "i18n: Settings did not render $1"
  settings_pid=$(vm 'hyprctl clients -j | jq -r "[.[] | select(.class == \"be.fuze.Settings\")][-1].pid"')
  "$ROOT/tools/vm" shot "$ROOT/build/i18n-$1.png" >/dev/null
  close_new be.fuze.Settings "$before"
  vm "kill $settings_pid 2>/dev/null || true"
  settings_pid=""
}

# Keys injected through QMP wake an output that an earlier acceptance test turned off.
key shift
for language in fr en; do
  vm "fuze config set datetime.language '$language'; systemctl --user restart fuze-shell"
  wait_for "$outputs" 'hyprctl layers -j | jq "[.[] | .levels[] | .[] | select(.namespace == \"fuze-bar\")] | length"' || fail "i18n: the shell did not load $language"
  expected=Rechercher
  title=Réglages
  [[ $language == en ]] && expected=Search title=Settings
  [[ $(vm 'fuze i18n tr Search') == "$expected" ]] || fail "i18n: command language differs"
  [[ $(vm 'fuze apps | jq -r ".[] | select(.id == \"be.fuze.Settings\") | .name"') == "$title" ]] || fail "i18n: application name differs"
  [[ $(vm 'fuze system locales | jq -r .locale') == "$region" ]] || fail "i18n: interface choice changed regional formats"
  [[ -n $before ]] || render_settings "$language" "$title"

done
vm 'scratch=$(mktemp); jq ".[\"\$meta\"].code = \"zz-i18n-test\" | .[\"\$meta\"].name = \"اختبار\" | .[\"\$meta\"].direction = \"rtl\" | .Settings = \"الإعدادات\" | .Search = \"بحث\" | .Language = \"اللغة\"" "$FUZE_PATH/i18n/fr.json" > "$scratch"; sudo install -m644 "$scratch" "$FUZE_PATH/i18n/zz-i18n-test.json"; rm "$scratch"'
vm "fuze config set datetime.language '$fixture'; systemctl --user restart fuze-shell"
wait_for "$outputs" 'hyprctl layers -j | jq "[.[] | .levels[] | .[] | select(.namespace == \"fuze-bar\")] | length"' || fail "i18n: the RTL shell did not load"
[[ $(vm 'fuze i18n catalog | jq -r .metadata.direction') == rtl ]] || fail "i18n: catalog direction was lost"
[[ -n $before ]] || render_settings rtl الإعدادات
pass "i18n: French and English render, formats stay independent, RTL requires only catalog data"

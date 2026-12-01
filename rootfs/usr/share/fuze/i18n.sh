# Before the package is installed, bootstrap messages use their English sources.
fuze_tr() {
  local share text=$1 name value start end arg
  share=${FUZE_PATH:-/usr/share/fuze}
  if [[ -z ${FUZE_PATH:-} && -n ${BASH_SOURCE[0]:-} ]]; then
    share=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
  fi
  shift
  if command -v fuze >/dev/null; then
    FUZE_PATH=$share fuze i18n tr -- "$text" "$@"
    return
  fi
  while [[ $text == *'{'*'}'* ]]; do
    start=${text%%\{*}
    end=${text#*\{}
    name=${end%%\}*}
    value="{$name}"
    for arg in "$@"; do
      [[ ${arg%%=*} == "$name" ]] && value=${arg#*=}
    done
    printf '%s%s' "$start" "$value"
    text=${end#*\}}
  done
  printf '%s\n' "$text"
}

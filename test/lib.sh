# Shared helpers for test files. Sourced, never executed.

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
export ROOT
# The messages the tests compare are the English sources, whatever the language of the session.
export LC_ALL=C.UTF-8

pass() { echo "ok - $1"; }

skip() { echo "ok - $1 # SKIP"; }

# Linux-only checks re-run themselves inside the build machine (tools/machine) when the tools are
# missing here.
need_tools() {
  local tool missing=()
  for tool in "$@"; do
    command -v "$tool" >/dev/null || missing+=("$tool")
  done
  (( ${#missing[@]} )) || return 0
  in_build_machine "${BASH_SOURCE[1]}"
}

# Re-run a test file inside the build machine. Inside it (FUZE_MACHINE), a missing tool fails:
# tools/machine installs them all.
in_build_machine() {
  local file
  file="$(cd -- "$(dirname -- "$1")" && pwd)/$(basename -- "$1")"
  if [[ -n ${FUZE_MACHINE:-} ]]; then
    fail "$(basename -- "$file" .sh): a tool is missing from the build machine (tools/machine installs them)"
  fi
  exec "$ROOT/tools/machine" bash "$file"
}

fail() {
  [[ -n ${2:-} ]] && echo "$2" >&2
  echo "not ok - $1" >&2
  exit 1
}

# Tracked files plus new files not yet added, so the pre-commit hook sees everything, minus the
# ones deleted but not yet staged.
repo_files() {
  local file
  while IFS= read -r file; do
    [[ ! -e $ROOT/$file && ! -L $ROOT/$file ]] || echo "$file"
  done < <(git -C "$ROOT" ls-files --cached --others --exclude-standard "$@" | sort -u)
}

# git grep over the same files. Only "no match" passes quietly: a bad pattern or pathspec fails.
repo_grep() { git -C "$ROOT" grep --untracked -I "$@" || (( $? == 1 )); }

# The fuze command, built into the target directory the tests share.
build_fuze() {
  export CARGO_TARGET_DIR=$ROOT/target/cargo
  cargo build -q --manifest-path "$ROOT/cli/Cargo.toml"
}

bash_files() {
  local file
  while IFS= read -r file; do
    case $file in
      migrations/*.sh | install/*.sh | test/lib.sh | test/*/lib.sh) echo "$file" ;;
      *) [[ $(head -n1 "$ROOT/$file" | tr -d '\0') == "#!/bin/bash"* ]] && echo "$file" ;;
    esac
  done < <(repo_files .)
}

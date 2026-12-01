#!/bin/bash
# Migrations are sourced by the runner: timestamp name, mode 0644, no shebang, first line says what it does.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

count=0
while IFS= read -r file; do
  [[ -f $ROOT/$file ]] || continue
  [[ $(basename "$file") =~ ^[0-9]{10}\.sh$ ]] || fail "$file must be named <unix-timestamp>.sh"
  [[ ! -x $ROOT/$file ]] || fail "$file must be mode 0644"
  first=$(head -n1 "$ROOT/$file")
  [[ $first == echo\ * ]] || fail "$file must start with: echo \"<what it does>\""
  count=$((count + 1))
done < <(repo_files 'migrations/*')
pass "migrations: $count checked"

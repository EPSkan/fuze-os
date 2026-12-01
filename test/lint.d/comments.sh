#!/bin/bash
# A comment says why, never what the next line does, and code is never left commented out: git
# keeps the history. These are the shapes such comments take.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

lead='^[[:space:]]*(//|#|--)[[:space:]]*'
what="${lead}(helper|function to|this (function|method|class|component|module|file|script)|import(s|ing)? |initiali[sz]e|create (a|an|the) |set (the|up) |get (the|a) |return (the|a) |loop (over|through)|iterate|check (if|whether) |define |declare |update (the|a) |handle (the|a) )"
code="${lead}(let |const |var |fn |pub fn |function |if \(|for \(|while \(|return [^ ]+;|[A-Za-z_][A-Za-z0-9_.]*\(.*\);[[:space:]]*$|\}[[:space:]]*$)"
hits=""
while IFS= read -r file; do
  [[ -f $ROOT/$file ]] || continue
  found=$({ grep -inE "$what" "$ROOT/$file" || true; grep -nE "$code" "$ROOT/$file" || true; } | sed "s|^|$file:|")
  [[ -n $found ]] && hits+="$found"$'\n'
done < <(repo_files '*.rs' '*.qml' '*.js' '*.lua' '*.swift' 'bin/*' 'install/*.sh' 'tools/*')

[[ -z $hits ]] || fail "comment that says what the code does, or code commented out" "$hits"
pass "comments: say why, no code commented out"

#!/bin/bash
# Pending work lives in issues: every TODO/FIXME/XXX carries an issue number, e.g. TODO(#12).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

# Patches to other projects carry their code as context, markers included.
hits=$(repo_grep -wnE 'TODO|FIXME|XXX|HACK' -- ':!test/lint.d/todo.sh' ':!AGENTS.md' ':!*.patch' \
  | { grep -vE '\b(TODO|FIXME|XXX|HACK)\(#[0-9]+\)' || true; })

[[ -z $hits ]] || fail "TODO without issue number" "$hits"
pass "todo: every marker has an issue number"

#!/bin/bash
# A worktree builds into the main checkout's build/, so worktrees never rebuild what it has.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
# Run from the pre-commit hook, git exports GIT_DIR and GIT_INDEX_FILE: they would aim every
# command below at this repository.
unset "${!GIT_@}"

tmp=$(cd "$(mktemp -d)" && pwd -P)
trap 'rm -rf "$tmp"' EXIT
git init -q "$tmp/main"
git -C "$tmp/main" -c user.name=t -c user.email=t@t commit -q --allow-empty -m "chore(test): start"
git -C "$tmp/main" config core.hooksPath "$ROOT/.githooks"
git -C "$tmp/main" worktree add -q "$tmp/other" -b other 2>/dev/null
[[ -L $tmp/other/build && $(readlink "$tmp/other/build") == "$tmp/main/build" ]] || fail "worktree build: not shared with the main checkout"
[[ ! -e $tmp/main/build/build ]] || fail "worktree build: the main checkout links to itself"
git -C "$tmp/other" checkout -q -b again
[[ -L $tmp/other/build ]] || fail "worktree build: a checkout replaced the link"
pass "worktree build: shared with the main checkout"

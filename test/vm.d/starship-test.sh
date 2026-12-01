#!/bin/bash
# Git states come from Starship, with counts and readable prompts in a terminal without our font.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

vm 'bash -s' <<'GUEST'
set -euo pipefail
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
mkdir "$temp/config"
selector='function starship; end; source "$FUZE_PATH/../fish/vendor_conf.d/fuze.fish"; if set -q STARSHIP_CONFIG; printf "%s" "$STARSHIP_CONFIG"; else; printf default; end'
select_prompt() {
  env -u STARSHIP_CONFIG -u SSH_CONNECTION XDG_CONFIG_HOME="$temp/config" "$@" \
    fish --no-config --interactive --command "$selector" 2>/dev/null
}
[[ $(select_prompt TERM_PROGRAM=ghostty) == "$FUZE_PATH/terminal/starship.toml" ]]
[[ $(select_prompt TERM_PROGRAM=other) == "$FUZE_PATH/terminal/starship-text.toml" ]]
[[ $(select_prompt TERM_PROGRAM=ghostty SSH_CONNECTION=test) == "$FUZE_PATH/terminal/starship-text.toml" ]]
[[ $(select_prompt TERM_PROGRAM=ghostty STARSHIP_CONFIG="$temp/custom.toml") == "$temp/custom.toml" ]]
touch "$temp/config/starship.toml"
[[ $(select_prompt TERM_PROGRAM=ghostty) == default ]]
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
export GIT_AUTHOR_NAME=Test GIT_COMMITTER_NAME=Test
export GIT_AUTHOR_EMAIL=test@example.invalid GIT_COMMITTER_EMAIL=test@example.invalid
export STARSHIP_CONFIG=$FUZE_PATH/terminal/starship-text.toml
test -f "$STARSHIP_CONFIG"
git init -q -b main "$temp/repo"
cd "$temp/repo"
printf 'initial\n' > modified
cp modified deleted
cp modified renamed
git add .
git commit -qm initial

expect() {
  local prompt
  prompt=$(starship prompt --terminal-width 200 | sed $'s/\033\[[0-9;]*m//g')
  [[ $prompt == *"$1"* ]] || { printf 'expected %s in: %s\n' "$1" "$prompt" >&2; exit 1; }
}

printf 'changed\n' >> modified
printf 'new\n' > untracked
git mv renamed moved
git rm -q deleted
expect 'M 1'
expect '? 1'
expect 'D 1'
expect 'R 1'
git add modified
expect 'A '
git stash push -qu
expect 'stash 1'
git stash drop -q
printf 'staged\n' >> modified
git add modified
expect 'A 1'
git reset --hard -q
rm modified
ln -s renamed modified
git add modified
expect 'T 1'
git reset --hard -q

# Tracking a local bare repository exercises both sides of a diverged branch without a network.
git init -q --bare "$temp/remote"
git remote add origin "$temp/remote"
git push -qu origin main
git checkout -qb remote-change
printf 'remote\n' > remote
git add remote
git commit -qm remote
git push -q origin HEAD:main
git checkout -q main
git fetch -q origin
expect 'v 1'
printf 'local\n' > local
git add local
git commit -qm local
expect 'v 1 ^ 1'
git rebase origin/main >/dev/null
expect '^ 1'

git checkout -q --detach
expect "$(git rev-parse --short=7 HEAD)"
git checkout -q main
git checkout -qb other
printf 'other\n' > modified
git commit -qam other
other=$(git rev-parse HEAD)
git checkout -q main
printf 'main\n' > modified
git commit -qam main
git merge other >/dev/null 2>&1 && exit 1
expect 'MERGING'
expect '! 1'
git merge --abort
git cherry-pick "$other" >/dev/null 2>&1 && exit 1
expect 'CHERRY-PICKING'
git cherry-pick --abort
git rebase other >/dev/null 2>&1 && exit 1
expect 'REBASING'
expect '1/1'
git rebase --abort
git bisect start HEAD HEAD~1 >/dev/null
expect 'BISECTING'
git bisect reset >/dev/null

# Both terminal variants report the same Git state, even though their symbols differ.
export STARSHIP_CONFIG=$FUZE_PATH/terminal/starship.toml
git checkout -q --detach
expect "$(git rev-parse --short=7 HEAD)"
GUEST

pass "starship: terminal selection, user overrides, counts, detached commit and Git operations"

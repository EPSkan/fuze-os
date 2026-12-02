#!/bin/bash
# The pacman hook names Nemo's entry Nemo, keeps its actions, follows it, and leaves nothing once it is gone.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
# The hook's command, run under a temporary root.
command=$(sed -n "s/^Exec = \/usr\/bin\/sh -c '\(.*\)'$/\1/p" "$ROOT/rootfs/usr/share/libalpm/hooks/fuze-nemo-name.hook")
command=${command//\/usr\//$probe/usr/}
own=$probe/usr/share/applications/nemo.desktop
entry=$probe/usr/local/share/applications/nemo.desktop
mkdir -p "${own%/*}"
printf '[Desktop Entry]\nName=Files\nName[fr]=Fichiers\nExec=nemo %%U\n\n[Desktop Action open-home]\nName=Home\nName[fr]=Dossier personnel\n' >"$own"
for _attempt in 1 2; do sh -c "$command"; done
[[ $(cat "$entry") == $'[Desktop Entry]\nName=Nemo\nExec=nemo %U\n\n[Desktop Action open-home]\nName=Home\nName[fr]=Dossier personnel' ]] ||
  fail "nemo name: the entry is not Nemo's own, named Nemo in every language" "$(cat "$entry")"
rm "$own"
sh -c "$command"
[[ ! -e $entry ]] || fail "nemo name: the entry outlives Nemo"
pass "nemo name: Nemo's entry named Nemo, gone with Nemo"

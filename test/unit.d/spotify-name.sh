#!/bin/bash
# The pacman hook renames the Spotify client's entry, follows it, and leaves nothing once it is gone.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
# The hook's command, run under a temporary root.
command=$(sed -n "s/^Exec = \/usr\/bin\/sh -c '\(.*\)'$/\1/p" "$ROOT/rootfs/usr/share/libalpm/hooks/fuze-spotify-name.hook")
command=${command//\/usr\//$probe/usr/}
own=$probe/usr/share/applications/spotify-launcher.desktop
entry=$probe/usr/local/share/applications/spotify-launcher.desktop
mkdir -p "${own%/*}"
printf '[Desktop Entry]\nName=Spotify (Launcher)\nExec=spotify-launcher %%U\n' >"$own"
for _attempt in 1 2; do sh -c "$command"; done
[[ $(cat "$entry") == $'[Desktop Entry]\nName=Spotify\nExec=spotify-launcher %U' ]] || fail "spotify name: the entry is not the client's, named Spotify" "$(cat "$entry")"
rm "$own"
sh -c "$command"
[[ ! -e $entry ]] || fail "spotify name: the entry outlives the client"
pass "spotify name: the client's entry named Spotify, gone with the client"

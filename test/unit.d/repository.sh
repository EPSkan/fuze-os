#!/bin/bash
# Repository precedence enables replacements without losing the existing pacman configuration.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools pacman-conf
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/etc"
cat > "$scratch/etc/pacman.conf" <<'CONF'
[options]
Architecture = auto
[core]
Server = https://arch.example/$arch
[fuze]
SigLevel = Optional TrustAll
Server = file:///packages
Usage = All
CONF
helper=$ROOT/rootfs/usr/share/fuze/configure-repository
bash "$helper" "$scratch"
first=$(cat "$scratch/etc/pacman.conf")
bash "$helper" "$scratch"
[[ $(cat "$scratch/etc/pacman.conf") == "$first" ]] || fail "repository: configuring twice changes the file"
[[ $(cat "$scratch/etc/pacman.conf.d/10-fuze.conf") == *'Usage = All'* ]] || fail "repository: an unknown setting was lost"
[[ $first == *'Architecture = auto'* && $first == *"Server = https://arch.example/\$arch"* ]] || fail "repository: Arch settings were lost"
# Resolve the include within the temporary root, as pacman does on the installed machine.
sed "s|/etc/pacman.conf.d/|$scratch/etc/pacman.conf.d/|" "$scratch/etc/pacman.conf" > "$scratch/check.conf"
[[ $(pacman-conf --config "$scratch/check.conf" --repo-list | head -n1) == fuze ]] || fail "repository: Fuze does not precede Arch"
rm "$scratch/etc/pacman.conf.d/10-fuze.conf"
cat > "$scratch/etc/pacman.conf" <<'CONF'
[options]
Architecture = auto
[core]
Server = https://arch.example/$arch
CONF
bash "$helper" "$scratch" https://packages.example
[[ $(cat "$scratch/etc/pacman.conf.d/10-fuze.conf") == $'[fuze]\nSigLevel = Required DatabaseOptional\nServer = https://packages.example' ]] || fail "repository: fresh installation did not retain signature verification"
first=$(cat "$scratch/etc/pacman.conf")
bash "$helper" "$scratch"
[[ $(cat "$scratch/etc/pacman.conf") == "$first" ]] || fail "repository: a fresh installation is not idempotent"
pass "repository: fresh and existing installation, Fuze first, settings preserved, idempotent"

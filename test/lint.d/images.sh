#!/bin/bash
# Screenshots prove a pull request and go in its description: the only images shipped are wallpapers and
# Fuze's pictures for an account (avatars), and the first session's welcome (ADR 0072).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(repo_files | grep -iE '\.(png|jpe?g|gif|webp|mp4|mov)$' | grep -vE '^rootfs/usr/share/fuze/(wallpapers|avatars|welcome)/') || true
[[ -z $hits ]] || fail "images outside the wallpapers, avatars and welcome: attach screenshots to the pull request" "$hits"
pass "images: only wallpapers, avatars and the welcome"

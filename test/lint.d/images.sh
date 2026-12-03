#!/bin/bash
# Screenshots prove a pull request and go in its description: the only images shipped are wallpapers,
# Fuze's pictures for an account (avatars) and the heads that drift over Settings (ADR 0072).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(repo_files | grep -iE '\.(png|jpe?g|gif|webp|mp4|mov)$' | grep -vE '^rootfs/usr/share/fuze/(wallpapers|avatars|heads)/') || true
[[ -z $hits ]] || fail "images outside the wallpapers, avatars and heads: attach screenshots to the pull request" "$hits"
pass "images: only wallpapers, avatars and heads"

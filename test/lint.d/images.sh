#!/bin/bash
# Screenshots prove a pull request and go in its description: the only images shipped are wallpapers,
# Fuze's pictures for an account (avatars), the first session's welcome (ADR 0072) and the heads that
# drift over Settings (ADR 0074).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

hits=$(repo_files | grep -iE '\.(png|jpe?g|gif|webp|mp4|mov)$' | grep -vE '^rootfs/usr/share/fuze/(wallpapers|avatars|welcome|heads)/') || true
[[ -z $hits ]] || fail "images outside the wallpapers, avatars, welcome and heads: attach screenshots to the pull request" "$hits"
pass "images: only wallpapers, avatars, the welcome and heads"

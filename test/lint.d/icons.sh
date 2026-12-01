#!/bin/bash
# Phosphor's MIT license asks that its copyright and permission notice travel with every copy.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

notices=$ROOT/THIRD_PARTY_NOTICES.md
grep -qF "Copyright (c) 2023 Phosphor Icons" "$notices" || fail "icons: Phosphor's copyright is missing from THIRD_PARTY_NOTICES.md"
grep -qF "The above copyright notice and this permission notice shall be included" "$notices" || fail "icons: the MIT permission notice is missing from THIRD_PARTY_NOTICES.md"
if rg -n '"[^"]*-symbolic"' "$ROOT/settings/src"; then
  fail "icons: Settings must use the shared glyphs instead of system icon names"
fi
pass "icons: Phosphor's notice present"

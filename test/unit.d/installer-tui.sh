#!/bin/bash
# Known failures must explain the refusal without opening the wizard.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo script
build_fuze
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export INSTALL_TEST_BINARY=$CARGO_TARGET_DIR/debug/fuze
export LC_ALL=C.UTF-8
cat > "$scratch/run" <<'STUB'
#!/bin/bash
exec "$INSTALL_TEST_BINARY" install tui --simulate --scenario "$INSTALL_TEST_SCENARIO"
STUB
chmod +x "$scratch/run"
for scenario in legacy secure_boot no_disks package_failure; do
  export INSTALL_TEST_SCENARIO=$scenario
  if PATH=$scratch:$PATH script --quiet --return --command "$scratch/run" "$scratch/terminal" < /dev/null > "$scratch/output"; then
    fail "installer TUI: a blocked machine reported success"
  fi
  ! grep -Fq $'\033[?1049h' "$scratch/output" || fail "installer TUI: a blocked machine opened the wizard"
  case $scenario in
    legacy) reason='UEFI' ;;
    secure_boot) reason='Secure Boot' ;;
    no_disks) reason='No installation target' ;;
    package_failure) reason='installation media could not be verified' ;;
  esac
  grep -q "$reason" "$scratch/output" || fail "installer TUI: no explanation for $scenario" "$(cat "$scratch/output")"
done
pass "installer TUI: boot, target and media failures stop before the wizard"

#!/bin/bash
# Spotify updates in the background: its download goes to the island, not a zenity window, and
# the timer checks often enough that spotify-launcher never downloads at launch.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

printf '#!/bin/bash\necho "$*" >> %q\n' "$scratch/calls" > "$scratch/fuze-shell"
# shellcheck disable=SC2016
printf '#!/bin/bash\necho "${*: -1}"\n' > "$scratch/fuze"
chmod +x "$scratch/fuze-shell" "$scratch/fuze"
printf '0\n# Downloading\n45\n100\n' | PATH=$scratch:$PATH "$ROOT/rootfs/usr/lib/fuze/island/zenity" --progress --title "Downloading spotify" --no-cancel
[[ $(paste -sd'|' "$scratch/calls") == "ipc call activity start Downloading Spotify|ipc call activity progress 0.00|ipc call activity progress 0.45|ipc call activity progress 1.00" ]] ||
  fail "spotify update: the download did not reach the island" "$(cat "$scratch/calls")"
# Cancelled in the island, the download stops: the launcher, zenity's parent, is stopped.
# shellcheck disable=SC2016
printf '#!/bin/bash\necho "$*" >> %q\n[[ $5 == 0.45 ]] && echo true\nexit 0\n' "$scratch/cancelled" > "$scratch/fuze-shell"
status=0
(printf '0\n45\n100\n' | PATH=$scratch:$PATH bash -c '"$0" --progress; echo running' "$ROOT/rootfs/usr/lib/fuze/island/zenity" > "$scratch/launcher") 2>/dev/null || status=$?
[[ $status != 0 && ! -s $scratch/launcher ]] || fail "spotify update: cancelled in the island, the launcher kept running"
[[ $(tail -1 "$scratch/cancelled") == "ipc call activity progress 0.45" ]] || fail "spotify update: the download went on after it was cancelled" "$(cat "$scratch/cancelled")"
service=$ROOT/rootfs/usr/lib/systemd/user/fuze-spotify-update.service
grep -qx 'Environment=PATH=/usr/lib/fuze/island:/usr/bin' "$service" || fail "spotify update: the island's zenity is not first on the service's PATH"
grep -q '^ExecStopPost=.*activity finish' "$service" || fail "spotify update: the island is not told the update ended"
grep -qx 'SuccessExitStatus=SIGTERM' "$service" || fail "spotify update: a cancelled download fails the install waiting on it"
grep -qx 'OnUnitActiveSec=12h' "$ROOT/rootfs/usr/lib/systemd/user/fuze-spotify-update.timer" || fail "spotify update: checks too seldom, the launcher would download at launch"

systemctl() { echo "systemctl $*" >> "$scratch/systemctl"; }
for _attempt in 1 2; do source "$ROOT/migrations/1791995310.sh" >/dev/null; done
grep -qx 'systemctl --user enable --now fuze-spotify-update.timer' "$scratch/systemctl" || fail "spotify update: the migration does not enable the timer"
pass "spotify update: the download shows in the island, can be cancelled there, checked twice a day, migration run twice"

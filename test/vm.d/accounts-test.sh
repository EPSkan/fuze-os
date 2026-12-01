#!/bin/bash
# Cached accounts stay usable without a keyring, selected calendars and shared QML views agree.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
vm 'bash -s' <<'GUEST'
set -euo pipefail
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
export XDG_CONFIG_HOME="$probe/config" XDG_CACHE_HOME="$probe/cache"
mkdir -p "$XDG_CONFIG_HOME/fuze" "$XDG_CACHE_HOME/fuze/accounts" "$probe/bin"
cat > "$XDG_CONFIG_HOME/fuze/accounts.toml" <<'TOML'
[[accounts]]
id = "fixture"
provider = "google"
email = "calendar@example.invalid"
calendars = true
contacts = true
TOML
today=$(date +%F)
tomorrow=$(date -d tomorrow +%F)
after=$(date -d '2 days' +%F)
jq -n --arg today "$today" --arg tomorrow "$tomorrow" --arg after "$after" --argjson now "$(date +%s)" '
  {synced_at:$now, calendar_synced_at:$now, contacts_synced_at:$now, error:"", calendar_error:"", contacts_error:"",
   calendars:[{id:"work",name:"Travail"},{id:"hidden",name:"Masqué"}],
   events:[{id:"meeting",calendar:"work",calendar_name:"Travail",title:"Réunion",start:($today+"T10:00:00Z"),end:($today+"T11:00:00Z"),all_day:false},
           {id:"days",calendar:"work",calendar_name:"Travail",title:"Journées de travail",start:$today,end:$after,all_day:true},
           {id:"next",calendar:"work",calendar_name:"Travail",title:"Prochain rendez-vous",start:($tomorrow+"T10:00:00Z"),end:($tomorrow+"T11:00:00Z"),all_day:false},
           {id:"private",calendar:"hidden",title:"Masqué",start:$today,end:$tomorrow,all_day:true}],
   contacts:[{id:"person",etag:"v1",name:"Camille Martin",given_name:"Camille",family_name:"Martin",email:"camille@example.invalid",phone:"+32 470 00 00 00"}]}' \
  > "$XDG_CACHE_HOME/fuze/accounts/fixture.json"
fuze accounts select fixture work --json >/dev/null
fuze calendar list --json | jq -e '.events | length == 3' >/dev/null
fuze contacts list --json | jq -e '.contacts[0].name == "Camille Martin"' >/dev/null
dbus-run-session -- fuze accounts sync --if-stale --json | jq -e '.accounts | length == 1' >/dev/null
cat > "$probe/bin/fuze" <<'SH'
#!/bin/bash
if [[ $1 == accounts && $2 == sync ]]; then
  printf 'sync\n' >> "$XDG_CACHE_HOME/sync-calls"
fi
exec /usr/bin/fuze "$@"
SH
chmod +x "$probe/bin/fuze"
export PATH="$probe/bin:$PATH"
ln -s "$FUZE_PATH/shell/Commons" "$probe/Commons"
ln -s "$FUZE_PATH/shell/Island" "$probe/Island"
cat > "$probe/shell.qml" <<'QML'
import QtQuick
import Quickshell
import qs.Commons
import qs.Island
ShellRoot {
  FloatingWindow {
    implicitWidth: 900
    implicitHeight: 900
    CalendarView { id: first; tokens: Settings.theme }
    Loader { id: second; x: 450; sourceComponent: CalendarView { tokens: Settings.theme } }
    Timer {
      interval: 100
      repeat: true
      running: Settings.ready
      onTriggered: {
        if (Calendars.data.events.length !== 3 || Calendars.loading) return
        if (Calendars.failed || Calendars.activeViews !== 2 || first.events.length !== 2 || first.upcoming.length !== 1 || second.item.events.length !== 2) { Qt.exit(1); return }
        first.selected = new Date(first.now.getFullYear(), first.now.getMonth(), first.now.getDate() + 1)
        if (first.events.length !== 2 || first.upcoming.length !== 0 || second.item.events.length !== 2) { Qt.exit(1); return }
        second.active = false
        finish.start()
        stop()
      }
    }
    Timer {
      id: finish
      interval: 100
      onTriggered: {
        if (Calendars.activeViews !== 1) { Qt.exit(1); return }
        console.log("connected accounts passed")
        Qt.quit()
      }
    }
  }
}
QML
timeout 10 quickshell -p "$probe" > "$probe/log" 2>&1 || { cat "$probe/log"; exit 1; }
grep -q 'connected accounts passed' "$probe/log" || { cat "$probe/log"; exit 1; }
[[ $(wc -l < "$XDG_CACHE_HOME/sync-calls") == 1 ]]
[[ $(stat -c %a "$XDG_CACHE_HOME/fuze/accounts") == 700 ]]
trap 'hyprctl output remove FUZE-ACCOUNTS >/dev/null 2>&1 || true; rm -rf "$probe"' EXIT
hyprctl output create headless FUZE-ACCOUNTS >/dev/null
: > "$XDG_CACHE_HOME/sync-calls"
cat > "$probe/shell.qml" <<'QML'
import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Island
ShellRoot {
  property int phase: 0
  Variants {
    model: Quickshell.screens
    delegate: FloatingWindow {
      required property var modelData
      screen: modelData
      implicitWidth: 450
      implicitHeight: 900
      CalendarView { tokens: Settings.theme }
    }
  }
  Process { id: unplug; command: ["hyprctl", "output", "remove", "FUZE-ACCOUNTS"] }
  Process { id: plug; command: ["hyprctl", "output", "create", "headless", "FUZE-ACCOUNTS"] }
  Timer {
    interval: 100
    repeat: true
    running: Settings.ready
    onTriggered: {
      if (Calendars.loading || Calendars.data.events.length !== 3) return
      if (Calendars.failed) { Qt.exit(1); return }
      if (phase === 0 && Calendars.activeViews === 2) { phase = 1; unplug.running = true }
      else if (phase === 1 && Calendars.activeViews === 1) { phase = 2; plug.running = true }
      else if (phase === 2 && Calendars.activeViews === 2) { console.log("calendar hotplug passed"); Qt.quit() }
    }
  }
}
QML
timeout 15 quickshell -p "$probe" > "$probe/hotplug.log" 2>&1 || { cat "$probe/hotplug.log"; exit 1; }
grep -q 'calendar hotplug passed' "$probe/hotplug.log" || { cat "$probe/hotplug.log"; exit 1; }
[[ $(wc -l < "$XDG_CACHE_HOME/sync-calls") == 1 ]]
GUEST
pass "accounts: offline cache, calendar selection, contacts, two screens, hotplug and one shared synchronization"

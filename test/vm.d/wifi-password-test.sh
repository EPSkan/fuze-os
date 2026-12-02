#!/bin/bash
# A Wi-Fi password being typed survives a refresh of the network list that reorders and adds rows.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
vm 'bash -s' <<'GUEST'
set -euo pipefail
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
mkdir "$probe/bin"
# The network listing comes from the probe alone: the real one would replace it.
printf '#!/bin/bash\n[[ $1 == network ]] && exec sleep 15\nexec /usr/bin/fuze "$@"\n' > "$probe/bin/fuze"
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
  LazyLoader {
    active: Settings.ready && I18n.ready
    FloatingWindow {
      id: win
      implicitWidth: 600
      implicitHeight: 600
      ControlView { id: view; tokens: Settings.theme; section: "network" }

      function listing(networks) {
        return { wifi: { present: true, on: true, networks: networks.map(([ssid, icon]) =>
          ({ ssid: ssid, icon: icon, secure: true, active: false, saved: false, action: "password" })) } }
      }
      function row(ssid) { return view.children.find(child => child.modelData?.ssid === ssid) }
      function field(ssid) { return row(ssid)?.children.find(child => child.input !== undefined) }

      Timer {
        property var typed: null
        property int step: 0
        interval: 100
        repeat: true
        running: true
        onTriggered: {
          if (step === 0) view.network = win.listing([["Home", "wifi-low"]])
          else if (step === 1) {
            view.asking = "Home"
            typed = win.field("Home")
            typed.input.insert(0, "secret")
            view.network = win.listing([["Cafe", "wifi"], ["Home", "wifi-mid"]])
          } else {
            if (win.field("Home") !== typed || typed.input.text !== "secret") { console.error("the typed password was lost"); Qt.exit(1); return }
            if (win.row("Home").modelData.icon !== "wifi-mid" || !win.row("Cafe")) { console.error("the rows did not follow the list"); Qt.exit(1); return }
            console.log("wifi password passed"); Qt.quit()
          }
          step++
        }
      }
    }
  }
}
QML
timeout 10 quickshell -p "$probe" > "$probe/log" 2>&1 || { cat "$probe/log"; exit 1; }
grep -q 'wifi password passed' "$probe/log" || { cat "$probe/log"; exit 1; }
GUEST
pass "Wi-Fi: a password being typed survives a refresh of the list"

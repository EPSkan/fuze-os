#!/bin/bash
# Animations off is reduced motion: the island fades but neither moves nor resizes over time, GTK
# apps stop animating, and Hyprland keeps windows still and crossfades workspaces.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
vm 'bash -s' <<'GUEST'
set -euo pipefail
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
for component in Commons Island Spotlight Dock; do
  ln -s "$FUZE_PATH/shell/$component" "$probe/$component"
done
cat > "$probe/shell.qml" <<'QML'
import QtQuick
import Quickshell
import qs.Commons
import qs.Island

ShellRoot {
  LazyLoader {
    active: Settings.ready && I18n.ready
    Bar {
      id: bar
      screen: Quickshell.screens[0]
      exclusiveZone: 0

      function animate(enabled) {
        Settings.all = Object.assign({}, Settings.all, { theme: Object.assign({}, Settings.theme, {
          animation: Object.assign({}, Settings.theme.animation, { enabled: enabled })
        }) })
      }

      // Starts from the resting field: an OSD may show while the probe comes up.
      Timer {
        interval: 100
        running: true
        repeat: true
        onTriggered: {
          const field = bar.contentItem.children.find(child => child.children.some(item => item.fieldItem !== undefined))
          // The island's shape follows the field at rest; the control card's never does.
          const island = bar.contentItem.children.find(child => child.tracking === true)
          if (bar.mode !== "idle" || field.opacity !== 1 || !island) return
          stop()
          bar.animate(true)
          bar.centerOpen = true
          if (field.opacity !== 1) { console.error("the field jumped with animations on"); Qt.exit(1); return }
          bar.centerOpen = false
          bar.animate(false)
          bar.centerOpen = true
          if (field.opacity !== 1) { console.error("the field vanished with animations off", field.opacity); Qt.exit(1); return }
          if (island.width !== island.destination.width) { console.error("the island resized over time with animations off"); Qt.exit(1); return }
          faded.field = field
          faded.start()
        }
      }

      Timer {
        id: faded
        property var field
        interval: Settings.theme.animation.fade * Settings.pace + 200
        onTriggered: {
          if (field.opacity !== 0) { console.error("the field did not fade out with animations off", field.opacity); Qt.exit(1); return }
          console.log("animation pace passed"); Qt.quit()
        }
      }
    }
  }
}
QML
timeout 10 quickshell -p "$probe" > "$probe/log" 2>&1 || { cat "$probe/log"; exit 1; }
grep -q 'animation pace passed' "$probe/log" || { cat "$probe/log"; exit 1; }
GUEST

trap 'vm "fuze config reset theme.animation.enabled"' EXIT
vm 'fuze config set theme.animation.enabled false'
wait_for false 'gsettings get org.gnome.desktop.interface enable-animations' || fail "animation pace: GTK apps still animate with animations off"
# shellcheck disable=SC2016 # jq's own variables
wait_for "fade false true" 'hyprctl animations -j | jq -r '\''.[0] | map({ (.name): . }) | add | "\(.workspaces.style) \(.windowsIn.enabled) \(.fade.enabled)"'\''' \
  || fail "animation pace: Hyprland still moves windows and slides workspaces with animations off"
pass "animation pace: animations off, the island fades without moving, GTK apps and Hyprland reduce motion"

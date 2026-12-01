import QtQuick
import Quickshell.Io
import Quickshell.Hyprland
import qs.Commons
import "dock.js" as Dock

Item {
  id: root
  required property var dock
  required property var slots
  property string lastCommand: ""
  property double published: 0

  function publish() {
    if (publisher.running)
      return
    const geometry = []
    for (let index = 0; index < slots.count; index++) {
      const slot = slots.itemAt(index)
      if (!slot)
        continue
      const point = slot.mapToItem(null, 0, 0)
      geometry.push({ windows: slot.item.windows.map(entry => entry.toplevel.HyprlandToplevel.address),
        x: point.x, y: point.y, size: slot.size })
    }
    const command = Dock.animationTargets(dock.screen.name, geometry, dock.edge,
      dock.screen.width, dock.screen.height, dock.width, dock.height,
      dock.shown && Settings.motion > 0 && dock.config.minimize_effect !== "none",
      dock.tokens.animation.minimize * Settings.motion, dock.config.minimize_effect === "genie")
    if (command === lastCommand && Date.now() - published < Dock.TARGET_HEARTBEAT)
      return
    lastCommand = command
    published = Date.now()
    publisher.command = ["hyprctl", "eval", command]
    publisher.running = true
  }

  Process { id: publisher }
  Timer {
    interval: Dock.TARGET_REFRESH
    running: true
    repeat: true
    triggeredOnStart: true
    onTriggered: root.publish()
  }
}

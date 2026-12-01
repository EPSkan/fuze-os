#!/bin/bash
# Real QML controls reverse continuously, keep their hit area and navigate across year boundaries.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
qml_probe 'desktop controls passed' <<'QML'
import QtQuick
import Quickshell
import qs.Commons
import qs.Island
ShellRoot {
  FloatingWindow {
    implicitWidth: 400
    implicitHeight: 400
    Toggle { id: toggle; tokens: Settings.theme }
    Icon { id: battery; x: 50; name: "battery-full"; color: "#ffffff" }
    CalendarView { id: calendar; y: 40; tokens: Settings.theme }
    Timer {
      interval: 100
      running: Settings.ready
      onTriggered: {
        const shape = battery.children.find(child => child.preferredRendererType !== undefined)
        if (shape.data[0].strokeWidth !== 1.5 * 256 / 24) { console.error("Regular icon inherited Bold stroke"); Qt.exit(1); return }
        const start = calendar.month
        calendar.offset = 12
        if (calendar.month.getFullYear() !== start.getFullYear() + 1 || calendar.month.getMonth() !== start.getMonth()) { Qt.exit(1); return }
        calendar.offset = -1
        const previous = new Date(start.getFullYear(), start.getMonth() - 1, 1)
        if (+calendar.month !== +previous) { Qt.exit(1); return }
        toggle.checked = true
        reverse.start()
      }
    }
    Timer {
      id: reverse
      interval: 80
      onTriggered: {
        const spring = toggle.children.find(child => child.velocity !== undefined)
        const before = spring.value
        const velocity = spring.velocity
        if (before <= 0 || velocity === 0) { Qt.exit(1); return }
        toggle.checked = false
        if (spring.value !== before || spring.velocity !== velocity) { Qt.exit(1); return }
        finish.start()
      }
    }
    Timer {
      id: finish
      interval: 900
      onTriggered: {
        const spring = toggle.children.find(child => child.velocity !== undefined)
        if (spring.moving || spring.value !== 0 || toggle.width !== Settings.theme.toggle.width || toggle.height !== Settings.theme.toggle.height) { Qt.exit(1); return }
        console.log("desktop controls passed")
        Qt.quit()
      }
    }
  }
}
QML
pass "desktop controls: live toggle reversals preserve motion, hit area stays fixed, calendar crosses years"

#!/bin/bash
# Check the actual QML springs and bubbles at the instant a pointer reversal retargets them.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
qml_probe 'motion probe passed' <<'QML'
import QtQuick
import Quickshell
import qs.Commons

ShellRoot {
  FloatingWindow {
    implicitWidth: 240
    implicitHeight: 100
    color: "transparent"
    SpringValue {
      id: spring
      value: 0
      to: 0
      delay: 200
      spring: Settings.theme.animation.spring.morph
    }
    Rectangle {
      id: field
      width: 40
      height: 40
      color: "transparent"
    }
    Bubbles {
      id: bubbles
      tokens: Settings.theme
      field: field
      edge: 40
      items: [{icon: "search"}, {icon: "cog"}]
      size: 30
      gap: 10
    }
    Timer {
      interval: 50
      running: Settings.ready
      onTriggered: { spring.to = 100; bubbles.shown = true; reverse.start() }
    }
    Timer {
      id: reverse
      interval: 16
      repeat: true
      onTriggered: {
        if (spring.value === 0 || !spring.moving) return
        stop()
        bubbles.shown = false
        returnEarly.start()
      }
    }
    Timer {
      id: returnEarly
      interval: 40
      onTriggered: {
        const before = bubbles.itemAt(0).x
        bubbles.shown = true
        if (Math.abs(bubbles.itemAt(0).x - before) > 0.001) {
          console.error("bubble jumped on reversal"); Qt.exit(1); return
        }
        spring.to = 0
        check.before = spring.value
        check.start()
      }
    }
    Timer {
      id: check
      property real before
      interval: 80
      onTriggered: {
        if (Math.abs(spring.value - before) < 0.001) {
          console.error("spring stalled on reversal"); Qt.exit(1); return
        }
        console.log("motion probe passed")
        Qt.quit()
      }
    }
  }
}
QML
pass "bar motion: QML bubbles preserve position and springs skip repeat delays on reversal"

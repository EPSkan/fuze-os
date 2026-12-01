#!/bin/bash
# The status card must follow its trigger after the bar's layout moves.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
qml_probe 'status position passed' <<'QML'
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
      property int step: 0
      // The step a fade begun at `from` has ended by, a 50 ms tick each, one tick to spare.
      function faded(from) { return from + Math.ceil(tokens.animation.fade * Settings.pace / 50) + 1 }

      Timer {
        interval: 50
        running: true
        repeat: true
        onTriggered: {
          const card = bar.contentItem.children.find(child => child.originRight !== undefined)
          if (!card?.anchor) { console.error("missing status anchor"); Qt.exit(1); return }
          const expected = card.anchor.mapToItem(bar.contentItem, card.anchor.width / 2, 0).x + bar.tokens.island.height / 2
          if (Math.abs(card.originRight - expected) > 0.01) {
            console.error("stale status origin", card.originRight, "expected", expected)
            Qt.exit(1)
            return
          }
          if (bar.step === 0) card.anchor.parent.x -= 100
          else if (bar.step === 1) bar.tab = "network"
          else if (bar.step === 2) card.anchor.parent.parent.parent.x -= 100
          else if (bar.step === 3) bar.controlOpen = true
          else if (bar.step === 27) {
            const width = card.width, height = card.height, x = card.x
            bar.controlOpen = false
            if (card.width !== width || card.height !== height || card.x !== x || card.contentOpacity !== 1) {
              console.error("status close jumped", width, height, "to", card.width, card.height)
              Qt.exit(1)
              return
            }
          } else if (bar.step === 28) {
            const width = card.width, height = card.height, x = card.x
            bar.controlOpen = true
            if (card.width !== width || card.height !== height || card.x !== x) {
              console.error("status reopen jumped")
              Qt.exit(1)
              return
            }
          } else if (bar.step === 48) bar.controlOpen = false
          else if (bar.step === 68) {
            if (card.visible || Math.abs(card.width - bar.tokens.island.height) > 1 || Math.abs(card.height - bar.tokens.island.height) > 1) {
              console.error("status close did not settle")
              Qt.exit(1)
              return
            }
            Settings.all = Object.assign({}, Settings.all, { theme: Object.assign({}, Settings.theme, {
              animation: Object.assign({}, Settings.theme.animation, { enabled: false })
            }) })
            bar.controlOpen = true
            if (card.width !== card.targetWidth || card.height !== card.targetHeight) {
              console.error("status ignored disabled motion on open")
              Qt.exit(1)
              return
            }
          } else if (bar.step === bar.faded(68)) {
            // Motion off keeps the fades (Settings.motion): the card is whole once its fade is over.
            if (card.opacity !== 1) {
              console.error("status did not fade in with motion off")
              Qt.exit(1)
              return
            }
            bar.controlOpen = false
            if (card.width !== bar.tokens.island.height || card.height !== bar.tokens.island.height) {
              console.error("status ignored disabled motion on close")
              Qt.exit(1)
              return
            }
          } else if (bar.step === bar.faded(bar.faded(68))) {
            if (card.visible) {
              console.error("status did not fade out with motion off")
              Qt.exit(1)
              return
            }
            console.log("status position passed"); Qt.quit()
          }
          bar.step++
        }
      }
    }
  }
}
QML
pass "status card: anchors follow layout, closing and reopening preserve geometry"

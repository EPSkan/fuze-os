#!/bin/bash
# A workspace drop grows in when its workspace is made and shrinks away when it goes, its
# neighbours sliding, rather than appearing and vanishing in one frame.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

home=$(vm 'hyprctl activeworkspace -j | jq .id')
trap 'vm "hyprctl dispatch \"hl.dsp.focus({ workspace = $home })\" >/dev/null"' EXIT
qml_probe 'workspace dots passed' <<'QML'
import QtQuick
import Quickshell
import Quickshell.Hyprland
import qs.Commons
import qs.Island

ShellRoot {
  FloatingWindow {
    implicitWidth: 400
    implicitHeight: 60

    Workspaces {
      id: dots
      tokens: Settings.theme
      monitor: Hyprland.focusedMonitor
    }
  }

  Timer {
    id: watch
    property string step: "start"
    property int home
    property int added
    property real before

    function slot(id) {
      return dots.children[0].children.find(child => child.modelData === id)
    }

    interval: 10
    repeat: true
    onTriggered: {
      if (step === "start") {
        if (!dots.monitor || !slot(dots.active)) return
        const base = dots.monitor.id * 10
        home = dots.active
        before = dots.implicitWidth
        added = Math.max(base, ...dots.spaces.filter(id => id > base && id <= base + 9)) + 1
        step = "adding"
        Hyprland.dispatch(`hl.dsp.focus({ workspace = ${added} })`)
      } else if (step === "adding") {
        if (!slot(added)) return
        // A drop and its gap arriving at once would widen the capsule by both.
        if (dots.implicitWidth - before >= dots.tokens.island.gap) { console.error("a new drop appeared at its full size"); Qt.exit(1); return }
        step = "growing"
        settle.start()
      } else if (step === "closing") {
        if (dots.spaces.includes(added)) return
        if (!slot(added)) { console.error("the drop of a closed workspace vanished at once"); Qt.exit(1); return }
        step = "shrinking"
      } else if (step === "shrinking" && !slot(added)) {
        console.log("workspace dots passed")
        Qt.quit()
      }
    }
  }

  // Once the drops already there have grown in.
  Timer {
    interval: settle.interval
    running: Settings.ready
    onTriggered: watch.start()
  }

  Timer {
    id: settle
    interval: Settings.theme.animation.spring.toggle.duration * Settings.motion + 300
    onTriggered: {
      watch.step = "closing"
      Hyprland.dispatch(`hl.dsp.focus({ workspace = ${watch.home} })`)
    }
  }
}
QML
pass "workspace dots: a drop grows in with its workspace and shrinks away after it"

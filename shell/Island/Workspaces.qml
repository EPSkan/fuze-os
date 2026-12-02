pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Hyprland
import qs.Commons
import "../Commons/colors.js" as Colors
import "workspaces.js" as Places

// The screen's desks in the resting island: a drop each, the active one long and in the accent.
Item {
  id: root

  readonly property var tokens: Settings.theme
  required property var monitor

  readonly property var mine: Hyprland.workspaces.values.filter(space => space.id > 0 && space.monitor === root.monitor)
  readonly property var spaces: Places.places(mine.map(space => space.id), (monitor?.id ?? 0) * 10)
  readonly property int active: mine.find(space => space.active)?.id ?? -1
  // The places drawn: those of `spaces`, and those just gone until they have shrunk away.
  property var shown: []
  onSpacesChanged: shown = Places.keep(shown, spaces)
  Component.onCompleted: shown = spaces
  // Each slot holds a drop and half a gap on either side, so a slot growing from nothing moves its
  // neighbours by exactly its share.
  implicitWidth: slots.width - tokens.island.gap
  implicitHeight: tokens.island.height

  Row {
    id: slots
    x: -root.tokens.island.gap / 2
    anchors.verticalCenter: parent.verticalCenter

    Repeater {
      model: ScriptModel { values: root.shown }

      Item {
        id: slot
        required property int modelData
        readonly property bool active: modelData === root.active
        readonly property bool leaving: !root.spaces.includes(modelData)
        readonly property real drop: root.tokens.workspaces.width + (root.tokens.workspaces.active_width - root.tokens.workspaces.width) * progress.value
        width: (drop + root.tokens.island.gap) * presence.value
        height: root.height
        opacity: 0
        Behavior on opacity { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace } }

        Component.onCompleted: {
          presence.jump(0)
          presence.restart()
          // Grown in from a plain drop: one already lengthened for the active workspace would stick
          // out of its slot while the slot opens.
          progress.jump(0)
          progress.restart()
          opacity = Qt.binding(() => slot.leaving ? 0 : 1)
        }

        // With reduced motion a drop only fades: a closed one keeps its room until it has.
        SpringValue {
          id: presence
          to: slot.leaving && (Settings.motion > 0 || slot.opacity === 0) ? 0 : 1
          spring: root.tokens.animation.spring.toggle
          pace: Settings.motion
          restDelta: 0.001
          restSpeed: 0.01
          onSettled: if (slot.leaving && slot.opacity === 0) root.shown = Places.keep(root.shown.filter(id => id !== slot.modelData), root.spaces)
        }

        SpringValue {
          id: progress
          to: slot.active ? 1 : 0
          spring: root.tokens.animation.spring.toggle
          pace: Settings.motion
          restDelta: 0.001
          restSpeed: 0.01
        }

        Rectangle {
          readonly property real stretch: Math.min(1, Math.abs(progress.velocity) / root.tokens.toggle.velocity) * root.tokens.toggle.stretch
          // A change of state fades, a change of theme does not.
          property real lit: slot.active ? 1 : 0
          property real over: area.containsMouse ? 1 : 0
          Behavior on lit { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace } }
          Behavior on over { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace } }
          anchors.centerIn: parent
          width: slot.drop * (1 + stretch)
          height: root.tokens.workspaces.height / (1 + stretch)
          scale: root.tokens.workspaces.appear_scale + (1 - root.tokens.workspaces.appear_scale) * presence.value
          radius: height / 2
          color: Colors.mix(Colors.mix(root.tokens.color.island_text_dim, root.tokens.color.island_text, over), root.tokens.color.accent, lit)
        }

        MouseArea {
          id: area
          anchors.fill: parent
          hoverEnabled: true
          cursorShape: Qt.PointingHandCursor
          onClicked: Hyprland.dispatch(`hl.dsp.focus({ workspace = ${slot.modelData} })`)
        }
      }
    }
  }
}

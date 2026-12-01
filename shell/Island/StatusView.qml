import QtQuick
import Quickshell
import qs.Commons
import "../Commons/clock.js" as Clock

// The status capsule: the date and time, as on a Mac menu bar. Its tabs beside it (Bar.qml) say
// the rest; the capsule never stands in for them.
Item {
  id: root

  required property var tokens
  // Lit like the tabs beside it: under the pointer or with its calendar open, grey otherwise.
  property bool active: false

  implicitWidth: label.implicitWidth
  implicitHeight: label.implicitHeight

  readonly property string format: Settings.all.datetime?.clock ?? "24h"
  readonly property string time: Clock.time(clock.date.getHours(), clock.date.getMinutes(), format)
  readonly property string meridiem: Clock.meridiem(clock.date.getHours(), format)
  readonly property string date: clock.date.toLocaleDateString(Qt.locale(), "ddd d MMM")
  readonly property string hour: time + (meridiem ? " " + meridiem : "")

  // Two lines of their own: the time changes every minute, the date only at midnight, and each
  // slides only when it changes.
  Row {
    id: label
    anchors.right: parent.right
    anchors.verticalCenter: parent.verticalCenter
    spacing: root.tokens.island.gap / 1.5

    Part { text: root.date }
    Part { text: root.hour }
  }

  component Part: SwapText {
    anchors.verticalCenter: parent.verticalCenter
    color: root.active ? root.tokens.color.island_text : root.tokens.color.island_text_dim
    family: root.tokens.font.ui
    pixelSize: root.tokens.font.px.body
    weight: Font.DemiBold
    duration: root.tokens.animation.fade * Settings.pace
  }

  SystemClock {
    id: clock
    precision: SystemClock.Minutes
  }
}

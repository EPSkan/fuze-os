import QtQuick
import Quickshell
import qs.Commons
import "../Commons/clock.js" as Clock

// The time, in the resting island and at the foot of its panel. It slides only when it changes.
SwapText {
  id: root

  readonly property var tokens: Settings.theme
  readonly property date now: clock.date
  readonly property string format: Settings.all.datetime?.clock ?? "24h"
  readonly property string meridiem: Clock.meridiem(now.getHours(), format)

  text: Clock.time(now.getHours(), now.getMinutes(), format) + (meridiem ? " " + meridiem : "")
  color: tokens.color.island_text
  family: tokens.font.ui
  pixelSize: tokens.font.px.body
  weight: Font.DemiBold
  duration: tokens.animation.fade * Settings.pace

  SystemClock {
    id: clock
    precision: SystemClock.Minutes
  }
}

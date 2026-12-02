import QtQuick
import qs.Commons
import "../Commons/colors.js" as Colors

Rectangle {
  id: root
  readonly property var tokens: Settings.theme
  property bool checked: false
  signal toggled()

  implicitWidth: tokens.toggle.width
  implicitHeight: tokens.toggle.height
  radius: height / 2
  // A change of state fades, a change of theme does not.
  property real lit: checked ? 1 : 0
  Behavior on lit { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace } }
  color: Colors.mix(tokens.color.island_highlight, tokens.color.accent, lit)
  border.color: Colors.mix(tokens.color.island_text_dim, tokens.color.accent, lit)
  border.width: 1
  scale: area.pressed && Settings.motion > 0 ? tokens.animation.press_scale : 1

  Press on scale {}

  SpringValue {
    id: position
    to: root.checked ? 1 : 0
    spring: root.tokens.animation.spring.toggle
    pace: Settings.motion
    restDelta: 0.001
    restSpeed: 0.01
  }

  Rectangle {
    readonly property real diameter: root.height - root.tokens.toggle.padding * 2
    readonly property real stretch: Math.min(1, Math.abs(position.velocity) / root.tokens.toggle.velocity) * root.tokens.toggle.stretch
    x: root.height / 2 + (root.width - root.height) * position.value - width / 2
    anchors.verticalCenter: parent.verticalCenter
    width: diameter * (1 + stretch)
    height: diameter / (1 + stretch)
    radius: height / 2
    color: Colors.mix(root.tokens.color.island_text_dim, root.tokens.color.accent_text, root.lit)
  }

  MouseArea {
    id: area
    anchors.fill: parent
    cursorShape: Qt.PointingHandCursor
    onClicked: root.toggled()
  }
  activeFocusOnTab: true
  Keys.onSpacePressed: toggled()
  Keys.onReturnPressed: toggled()
}

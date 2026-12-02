import QtQuick
import qs.Commons
import "model.js" as Model

// A level on a track: drag or click to set it, scroll with a wheel or a trackpad to nudge it. Not
// interactive, it only shows how far something is.
Item {
  id: root

  readonly property var tokens: Settings.theme
  property real value: 0
  property bool interactive: true
  property real thickness: tokens.slider.height
  signal moved(real value)

  implicitHeight: thickness * 3

  Rectangle {
    id: track

    anchors.verticalCenter: parent.verticalCenter
    // Grows evenly from its middle while held: rounded, it would step and sit half a pixel off.
    anchors.alignWhenCentered: false
    width: parent.width
    // Thicker while held, as a sign the level follows the pointer.
    height: root.thickness * (area.containsMouse || area.pressed ? root.tokens.slider.grow : 1)
    radius: height / 2
    color: root.tokens.color.island_highlight

    Behavior on height { NumberAnimation { duration: root.tokens.animation.fade * Settings.motion } }

    Rectangle {
      width: Math.max(parent.height, parent.width * root.value)
      visible: root.value > 0
      height: parent.height
      radius: parent.radius
      color: root.tokens.color.accent
    }
  }

  MouseArea {
    id: area

    anchors.fill: parent
    enabled: root.interactive
    hoverEnabled: true
    cursorShape: Qt.PointingHandCursor
    onPressed: mouse => root.moved(Model.sliderValue(mouse.x, width))
    onPositionChanged: mouse => {
      if (pressed)
        root.moved(Model.sliderValue(mouse.x, width))
    }
    onWheel: wheel => root.moved(Model.wheelLevel(root.value, wheel.angleDelta.y, wheel.pixelDelta.y))
  }
}

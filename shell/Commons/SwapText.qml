pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Effects

// Spotlight's placeholder: a line of text that changes by sliding. The new words come up from
// `travel` below, fading in and sharpening from `blur`; the old ones rise as far and blur away,
// both over `duration` ms of the theme's ease-out.
Item {
  id: root

  property string text
  // A theme color string, in Qt's order as Settings gives it.
  property string color
  property string family
  required property real pixelSize
  property int weight: Font.Normal
  property int renderType: Text.NativeRendering
  property real travel: 10
  property real blur: 5
  required property int duration
  property Line current: first
  readonly property var easeOut: Settings.theme.animation.curve.ease_out.concat([1, 1])
  // Reduced motion: the words only fade.
  readonly property real reach: Settings.motion > 0 ? travel : 0

  implicitWidth: current.implicitWidth
  implicitHeight: current.implicitHeight

  onTextChanged: {
    if (current.text === text)
      return
    const next = current === first ? second : first
    next.text = text
    current.leave()
    current = next
    next.enter()
  }

  Component.onCompleted: first.text = text

  Line {
    id: first
    opacity: 1
  }

  Line {
    id: second
  }

  component Line: Text {
    id: line

    property real shift: 0

    function enter() {
      leaving.stop()
      shift = root.reach
      arriving.restart()
    }

    function leave() {
      arriving.stop()
      leaving.restart()
    }

    anchors.verticalCenter: parent.verticalCenter
    anchors.verticalCenterOffset: shift
    // Given a width, the words are cut short to it; otherwise they take what they need.
    width: root.width > 0 ? root.width : implicitWidth
    elide: Text.ElideRight
    opacity: 0
    visible: opacity > 0
    color: root.color
    font.family: root.family
    font.pixelSize: root.pixelSize
    font.weight: root.weight
    font.features: { "tnum": 1 }
    renderType: root.renderType

    // Blurred only while it moves: once still, the text renders without a layer.
    layer.enabled: opacity < 1
    layer.effect: MultiEffect {
      blurEnabled: true
      blur: 1 - line.opacity
      blurMax: root.blur * 2
    }

    ParallelAnimation {
      id: arriving
      NumberAnimation { target: line; property: "opacity"; to: 1; duration: root.duration; easing.type: Easing.BezierSpline; easing.bezierCurve: root.easeOut }
      NumberAnimation { target: line; property: "shift"; to: 0; duration: root.duration; easing.type: Easing.BezierSpline; easing.bezierCurve: root.easeOut }
    }

    ParallelAnimation {
      id: leaving
      NumberAnimation { target: line; property: "opacity"; to: 0; duration: root.duration; easing.type: Easing.BezierSpline; easing.bezierCurve: root.easeOut }
      NumberAnimation { target: line; property: "shift"; to: -root.reach; duration: root.duration; easing.type: Easing.BezierSpline; easing.bezierCurve: root.easeOut }
    }
  }
}

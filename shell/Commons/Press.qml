import QtQuick

// How a control eases into its pressed look and back, the same for every press. A size goes at
// Settings.motion, a shade at Settings.pace.
Behavior {
  id: root

  property real pace: Settings.motion

  NumberAnimation {
    duration: Settings.theme.animation.press * root.pace
    easing.type: Easing.BezierSpline
    easing.bezierCurve: Settings.theme.animation.curve.out.concat([1, 1])
  }
}

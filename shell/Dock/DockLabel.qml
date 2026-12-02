import QtQuick
import qs.Commons

// The name of the hovered dock icon: one pill for the whole dock. It sits on its icon at once,
// its width morphs to the new name, and it fades in and out where it is. While it fades out it
// keeps its last place and name: a pill sent back to 0 showed for a moment at the screen's edge.
Rectangle {
  id: root

  readonly property var tokens: Settings.theme
  readonly property var look: tokens.dock
  required property real settle
  required property var curve
  required property bool vertical
  required property string edge
  // Where the hovered icon's centre is along the dock, in the parent's coordinates, and its name;
  // NaN and "" when no icon is hovered.
  required property real target
  required property string targetText
  // Where the pill sits across the dock: its edge nearest the screen edge.
  required property real across

  readonly property bool shown: !isNaN(target)
  property real centre: 0
  property string text: ""
  property real rise: shown ? 0 : look.gap * 2

  onTargetChanged: if (shown) centre = target
  onTargetTextChanged: if (targetText) text = targetText
  Component.onCompleted: if (shown) centre = target

  opacity: shown ? 1 : 0
  visible: opacity > 0
  width: name.implicitWidth + 2 * tokens.island.padding
  height: tokens.island.row_height
  radius: height / 2
  color: tokens.color.island
  // It rises into place from the dock side, as it does over a bottom dock.
  x: vertical ? across + (edge === "right" ? rise : -rise) : centre - width / 2
  y: vertical ? centre - height / 2 : across - height + rise

  Behavior on width { NumberAnimation { duration: root.settle; easing.type: Easing.BezierSpline; easing.bezierCurve: root.curve } }
  Behavior on opacity { NumberAnimation { duration: root.tokens.animation.settle * Settings.pace; easing.type: Easing.BezierSpline; easing.bezierCurve: root.curve } }
  Behavior on rise { NumberAnimation { duration: root.settle; easing.type: Easing.BezierSpline; easing.bezierCurve: root.curve } }

  Label {
    id: name
    anchors.centerIn: parent
    // The pill slides and widens by fractions of a pixel: the name keeps to its middle.
    anchors.alignWhenCentered: false
    text: root.text
  }
}

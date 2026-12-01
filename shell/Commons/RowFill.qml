import QtQuick

// The hover of a list: one fill travels to the row under the pointer along the theme's hover
// curve, and fades in where it first shows instead of sliding in from wherever it last was. It has
// no size of its own and draws under the rows; a Column hides what has no size, so a list that is
// a Column gives it the Column's parent.
Item {
  id: root

  z: -1

  property Item row: null
  property bool travels: false
  readonly property var curve: Settings.theme.animation.curve.hover.concat([1, 1])

  // Still fading out, it travels from where it was rather than appearing anew.
  function moveTo(target) {
    travels = fill.opacity > 0
    row = target
    if (!target)
      return
    const at = target.mapToItem(root, 0, 0)
    fill.x = at.x
    fill.y = at.y
    fill.width = target.width
    fill.height = target.height
    fill.bottomLeftRadius = target.bottomRadius
    fill.bottomRightRadius = target.bottomRadius
  }

  Rectangle {
    id: fill

    radius: Settings.theme.radius.small
    color: Settings.theme.color.island_highlight
    opacity: root.row ? 1 : 0
    // Pressed with its row, which it lies under.
    scale: root.row?.pressed && Settings.motion > 0 ? Settings.theme.animation.press_scale : 1

    Behavior on y { enabled: root.travels; NumberAnimation { duration: Settings.theme.animation.hover_move * Settings.motion; easing.type: Easing.BezierSpline; easing.bezierCurve: root.curve } }
    Behavior on opacity { NumberAnimation { duration: Settings.theme.animation.hover_fade * Settings.pace } }
    Press on scale {}
  }
}

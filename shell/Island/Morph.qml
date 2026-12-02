pragma ComponentBehavior: Bound

import QtQuick
import qs.Commons
import "../Commons/shape.js" as Shape

// The one shape of the island, hung from the screen's top edge: it turns into whatever it holds.
// Given new content, it resizes along the theme's curve while the old content fades out and the
// new one fades in over it: no state ever jumps. Two loaders take turns so both contents exist
// during the crossfade.
Rectangle {
  id: root

  readonly property var tokens: Settings.theme
  property Component content
  property Slot current: first
  readonly property Item item: current.item as Item
  readonly property real padding: tokens.island.padding
  property real horizontalPadding: padding
  // Where the shape is heading, before the animation.
  readonly property real targetWidth: item ? item.implicitWidth + 2 * horizontalPadding : 0
  property real verticalPadding: padding
  readonly property real targetHeight: Math.max(lineHeight, item ? item.implicitHeight + verticalPadding : 0)
  property size destination: Qt.size(targetWidth, targetHeight)
  readonly property int morphDuration: tokens.animation.morph * Settings.motion
  readonly property int fadeDuration: tokens.animation.fade * Settings.pace
  // Qt's bezier splines end on an explicit (1, 1).
  readonly property var fadeCurve: tokens.animation.curve.fade.concat([1, 1])

  // Its size follows its content on the morph spring: it starts slowly, so a change of state
  // never reads as a jump.
  SpringValue {
    id: shapeWidth
    to: root.destination.width
    spring: root.tokens.animation.spring.morph
    pace: Settings.motion
  }

  SpringValue {
    id: shapeHeight
    to: root.destination.height
    spring: root.tokens.animation.spring.morph
    pace: Settings.motion
  }

  width: shapeWidth.value
  height: shapeHeight.value

  property real lineHeight: tokens.island.height
  radius: Shape.radius(height, lineHeight, tokens.radius.large)
  // Square where it meets the screen's edge. The hairline parts it from a light window; the bar
  // hides its top stroke above the screen.
  topLeftRadius: 0
  topRightRadius: 0
  color: tokens.color.island
  border.width: tokens.island.edge
  border.color: tokens.color.island_edge

  // A new key with the same content shows it anew, as another content would: one notification
  // giving way to the next.
  property var key
  onKeyChanged: swap()
  onContentChanged: swap()
  Component.onCompleted: swap()

  function swap() {
    if (current.sourceComponent === content && current.key === key)
      return
    // From nothing (the island at rest), the content arrives as any other: after the shape.
    if (!current.sourceComponent) {
      current.opacity = 0
      current.key = key
      current.sourceComponent = content
      current.enter(false)
      return
    }
    const next = current === first ? second : first
    // The content coming back while it fades out turns round where it is, with what it held.
    const back = next.sourceComponent === content && next.key === key
    if (!back) {
      next.key = key
      // Emptied and hidden first: a slot still fading out keeps its old item and its opacity.
      next.sourceComponent = null
      next.opacity = 0
      next.sourceComponent = content
    }
    current.exit()
    current = next
    next.enter(back)
  }

  // Qt clips to rectangles only. Inset by the part of the radius a corner cuts off (1 - 1/sqrt 2),
  // the clip fits inside the rounded shape, so content never shows past a corner mid-morph.
  Item {
    id: clipper

    anchors.fill: parent
    anchors.margins: root.radius * (1 - Math.SQRT1_2)
    clip: true

    Slot {
      id: first
      opacity: 1
    }

    Slot {
      id: second
    }
  }

  // The outgoing content fades out at once, shrinking a little; the incoming one waits for the
  // shape to be mostly there, then grows into place. Started by hand rather than through a
  // Behavior: a Behavior would read the pause before knowing which way the slot is going.
  component Slot: Loader {
    id: slot

    readonly property bool shown: root.current === this
    property var key

    // Back from its fade out, the content has nothing to wait for: it fades in from where it is.
    property bool resuming: false

    function enter(resume) {
      leave.stop()
      resuming = resume
      arrive.restart()
    }

    function exit() {
      arrive.stop()
      leave.restart()
    }

    // Centred on a whole pixel of the screen, not of the shape: the shape sits and grows by
    // fractions of a pixel, and rounding twice (the shape, then the content in it) makes the text
    // jump a pixel and back as it resizes. Text stays sharp, and still while the centre stays.
    x: Math.round(root.x + parent.x + (parent.width - width) / 2) - root.x - parent.x
    // Taller than the shape while it still grows, the content keeps to its top: a field at the
    // head of a panel stays where it is as the panel opens under it.
    y: Math.round(root.y + parent.y + Math.max(0, (parent.height - height) / 2)) - root.y - parent.y
    // The content's own size, set rather than left to the loader: a slot used again would hold
    // a new content to the size of the one before, cutting its words short.
    width: item?.implicitWidth ?? 0
    height: item?.implicitHeight ?? 0
    // Keyboard focus has to flow through the loader to reach a search or password field.
    focus: shown
    opacity: 0
    scale: Settings.motion > 0 ? 0.94 + 0.06 * opacity : 1
    // The incoming slot is visible from the start: an invisible item cannot take the keyboard.
    visible: shown || opacity > 0

    SequentialAnimation {
      id: arrive

      PauseAnimation { duration: slot.resuming ? 0 : root.morphDuration / 3 }
      NumberAnimation { target: slot; property: "opacity"; to: 1; duration: root.fadeDuration; easing.type: Easing.BezierSpline; easing.bezierCurve: root.fadeCurve }
    }

    NumberAnimation {
      id: leave

      target: slot
      property: "opacity"
      to: 0
      duration: root.fadeDuration
      easing.type: Easing.BezierSpline
      easing.bezierCurve: root.fadeCurve
      onFinished: slot.sourceComponent = null
    }
  }
}

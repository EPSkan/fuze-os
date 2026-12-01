pragma ComponentBehavior: Bound

import QtQuick
import qs.Commons
import "../Commons/shape.js" as Shape

// One black shape that turns into whatever it holds. Given new content, it resizes along the
// theme's curve while the old content fades out and the new one fades in over it: no state ever
// jumps. Two loaders take turns so both contents exist during the crossfade.
Rectangle {
  id: root

  required property var tokens
  property Component content
  // Whether the content may hold the keyboard: two morphs in one window must not both claim it.
  property bool takesFocus: true
  // The content alone, under the shape's own fade: a card draining away hides its content first.
  property real contentOpacity: 1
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

  // Following another shape frame by frame (the search field, drawn as this one), instead of
  // its own content. Let go, it resizes from that shape's size to its content's.
  property bool tracking: false
  property size track: Qt.size(0, 0)
  // How fast the followed shape resizes: let go, the shape keeps that speed.
  property size trackSpeed: Qt.size(0, 0)
  readonly property real widthSpeed: shapeWidth.velocity
  readonly property real heightSpeed: shapeHeight.velocity

  // Its size follows its content on the morph spring, as the search field does: it starts slowly,
  // so a change of state never reads as a jump.
  SpringValue {
    id: shapeWidth
    to: root.tracking ? root.track.width : root.destination.width
    spring: root.tokens.animation.spring.morph
    pace: Settings.motion
  }

  SpringValue {
    id: shapeHeight
    to: root.tracking ? root.track.height : root.destination.height
    spring: root.tokens.animation.spring.morph
    pace: Settings.motion
  }

  width: tracking ? track.width : shapeWidth.value
  height: tracking ? track.height : shapeHeight.value

  // While it follows, the springs stand where the followed shape is, to start from there.
  onTrackChanged: {
    if (tracking) {
      shapeWidth.jump(track.width, trackSpeed.width)
      shapeHeight.jump(track.height, trackSpeed.height)
    }
  }

  property real lineHeight: tokens.island.height
  radius: Shape.radius(height, lineHeight, tokens.radius.large)
  color: tokens.color.island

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
    opacity: root.contentOpacity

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
    y: Math.round(root.y + parent.y + (parent.height - height) / 2) - root.y - parent.y
    // The content's own size, set rather than left to the loader: a slot used again would hold
    // a new content to the size of the one before, cutting its words short.
    width: item?.implicitWidth ?? 0
    height: item?.implicitHeight ?? 0
    // Keyboard focus has to flow through the loader to reach a search or password field.
    focus: shown && root.takesFocus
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

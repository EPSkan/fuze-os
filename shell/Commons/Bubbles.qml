pragma ComponentBehavior: Bound

import QtQuick

// Round buttons that bud out of a field and go back into it, the Spotlight component's
// shortcuts made reusable: they come out stacked on the last one and spread back toward the
// field a beat apart (animation.spring.bubble, animation.bubble_stagger), and gather on it again as
// the field grows back over them.
// A sibling of the field; draw a Goo under both for the liquid necks. `direction` is 1 to bud
// to the right of the field's edge, -1 to the left.
Item {
  id: root

  required property var tokens
  // The shape they come from, a sibling with x, y, width, height.
  required property Item field
  // Where the field's edge they leave from stands once they are all out: its right end for
  // direction 1, its left end for -1. The field may still be moving there.
  required property real edge
  // [{ icon, label }]
  property var items: []
  property bool shown: false
  // Their top, in the field's coordinates' parent: level with the field's by default.
  property real level: field.y
  property int direction: 1
  property real size: 64
  property real gap: 16
  property real glyph: size * 7 / 16
  property real pace: 1
  property int hovered: -1
  readonly property alias count: buttons.count
  signal activated(int index)

  function itemAt(index) {
    return buttons.itemAt(index)
  }

  Repeater {
    id: buttons

    // By count, not by the list: a list that changes (a glyph following the volume) would make
    // every button anew, hidden.
    model: root.items.length

    Rectangle {
      id: button

      required property int index
      readonly property var modelData: root.items[index] ?? ({})
      readonly property int n: root.items.length
      // Once all are out: after the field's edge, then the buttons before it.
      readonly property real slot: root.direction > 0
        ? root.edge + root.gap + index * (root.size + root.gap)
        : root.edge - root.gap - root.size - index * (root.size + root.gap)
      readonly property bool wanted: root.shown

      // Motion's animate and exit. They come out from where the exit leaves them, stacked on
      // the last one, which stays put while the others spread back toward the field: what the
      // component does from its second hover on (Motion starts from the exit's place, not from
      // `initial`).
      function stacked() {
        return root.direction * (root.gap + root.size) * (n - index - 1)
      }

      function arrive() {
        if (!visible) {
          offset.jump(stacked())
          grow.jump(0.7)
        }
        visible = true
        offset.go(0)
        grow.go(1)
      }

      function leave() {
        offset.go(stacked())
        grow.go(0.7)
      }

      onWantedChanged: wanted ? arrive() : leave()
      // A button added while the others are out comes out too.
      Component.onCompleted: if (wanted) arrive()

      x: slot + offset.value
      y: root.level
      width: root.size
      height: width
      radius: width / 2
      scale: grow.value * held
      visible: false
      color: root.tokens.color.island

      SpringValue {
        id: offset
        spring: root.tokens.animation.spring.bubble
        delay: button.index * root.tokens.animation.bubble_stagger
        pace: root.pace
      }

      SpringValue {
        id: grow
        to: 1
        spring: root.tokens.animation.spring.bubble
        delay: button.index * root.tokens.animation.bubble_stagger
        pace: root.pace
        restDelta: 0.01
        restSpeed: 0.05
        // Gone once shrunk back under the field. Not on the slide: the last button has none on
        // its way out, and would vanish at once.
        onSettled: if (!button.wanted) button.visible = false
      }

      // The component's opacity-30 reads on its pale circles; light on black it is too faint.
      property real lit: area.containsMouse ? 1 : 0.6

      Behavior on lit { NumberAnimation { duration: root.tokens.animation.quick * Settings.pace } }

      property real held: area.pressed && root.pace > 0 ? root.tokens.animation.press_scale : 1

      Press on held { pace: root.pace }

      // How far out of the field the button is, as a share of its width: the field covers the
      // buttons in the component, so a glyph shows only as its button leaves it.
      readonly property real clearance: {
        const free = root.direction > 0 ? x + width - (root.field.x + root.field.width) : root.field.x - x
        return Math.max(0, Math.min(1, free / width))
      }

      // Dim, full under the pointer, over 200 ms. Each glyph rides in the liquid as the buttons
      // fan out, overlapping its neighbours' while they touch, as in the component: hidden until
      // they part, the buttons came out as blank blots.
      Icon {
        anchors.centerIn: parent
        name: button.modelData.icon
        color: root.tokens.color.island_text
        size: root.glyph
        opacity: button.lit * button.clearance
      }

      MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onContainsMouseChanged: {
          if (containsMouse)
            root.hovered = button.index
          else if (root.hovered === button.index)
            root.hovered = -1
        }
        onClicked: root.activated(button.index)
      }
    }
  }
}

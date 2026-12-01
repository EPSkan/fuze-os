import QtQuick

// The liquid layer (goo.frag) under a field and the circles around it, all siblings of this
// item: their outlines melt together where they come close, so only the necks between them
// show from under the crisp shapes drawn on top. Up to eight circles.
ShaderEffect {
  id: root

  required property var tokens
  // A rounded rectangle (x, y, width, height, radius), or null.
  property Item field: null
  // Anything with count and itemAt(index) (a Repeater): each visible item a circle, scaled.
  property var circles: null
  // How far apart two outlines still melt, in pixels.
  property real reach: 0

  fragmentShader: Qt.resolvedUrl("goo.frag.qsb")

  property size size: Qt.size(width, height)
  property vector4d box: root.field ? Qt.vector4d(root.field.x - x, root.field.y - y, root.field.width, root.field.height) : Qt.vector4d(0, 0, 0, 0)
  property real boxRadius: root.field?.radius ?? 0
  property real hasBox: root.field && root.field.visible ? 1 : 0
  property vector4d circle0: circle(0)
  property vector4d circle1: circle(1)
  property vector4d circle2: circle(2)
  property vector4d circle3: circle(3)
  property vector4d circle4: circle(4)
  property vector4d circle5: circle(5)
  property vector4d circle6: circle(6)
  property vector4d circle7: circle(7)
  property color ink: tokens.color.island

  // By index: reading the count makes the binding follow the circles' creation.
  function circle(index) {
    const item = circles && circles.count > index ? circles.itemAt(index) : null
    return item && item.visible
      ? Qt.vector4d(item.x - x + item.width / 2, item.y - y + item.height / 2, item.width / 2 * item.scale, 1)
      : Qt.vector4d(0, 0, 0, 0)
  }
}

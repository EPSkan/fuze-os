import QtQuick
import "spring.js" as Spring

// A number that follows `to` like a Motion spring: a spring of the theme (animation.spring, its
// duration and bounce), started after `delay`, and keeping its velocity when a new target
// interrupts it.
// `jump()` sets a value at once, for where an animation starts, with the speed another spring had
// there when it hands over; `go()` sets the target and starts even when the target is unchanged
// (after a jump).
Item {
  id: root

  property real to: 0
  property real value: to
  property real velocity: 0
  required property var spring
  property int delay: 0
  // Motion's resting thresholds: pixels by default; scale and opacity want finer ones.
  property real restDelta: 0.5
  property real restSpeed: 2
  // Durations are multiplied by this (the theme's animation pace); 0 jumps straight to targets.
  property real pace: 1
  readonly property bool moving: frames.running
  signal settled()

  property var model: Spring.fromDuration(spring.duration, spring.bounce)
  property real start: 0
  property real startVelocity: 0
  property real elapsed: 0

  function jump(newValue, newVelocity = 0) {
    frames.stop()
    value = newValue
    velocity = newVelocity
  }

  function go(target) {
    if (to === target)
      restart()
    else
      to = target
  }

  function restart() {
    // A target bound to items still being created can be NaN for a moment: a spring started from
    // or toward it would stay NaN for good.
    if (!isFinite(to))
      return
    if (pace <= 0 || !isFinite(value)) {
      jump(to)
      settled()
      return
    }
    start = value - to
    startVelocity = velocity
    elapsed = frames.running ? 0 : -delay / 1000
    frames.restart()
  }

  onToChanged: restart()

  FrameAnimation {
    id: frames

    onTriggered: {
      root.elapsed += frameTime / root.pace
      if (root.elapsed <= 0)
        return
      const state = Spring.step(root.model, root.start, root.startVelocity, root.elapsed)
      if (Spring.resting(state.x, state.v, root.restDelta, root.restSpeed)) {
        stop()
        root.value = root.to
        root.velocity = 0
        root.settled()
        return
      }
      root.value = root.to + state.x
      root.velocity = state.v
    }
  }
}

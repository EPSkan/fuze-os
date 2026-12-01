const test = require("node:test")
const assert = require("node:assert/strict")
const spring = require("../../../shell/Commons/spring.js")

test("duration and bounce: damping ratio is 1 - bounce, settled by the duration", () => {
  for (const [duration, bounce] of [[800, 0.2], [500, 0.2], [300, 0]]) {
    const s = spring.fromDuration(duration, bounce)
    const ratio = s.damping / (2 * Math.sqrt(s.stiffness * s.mass))
    assert.ok(Math.abs(ratio - Math.max(0.05, 1 - bounce)) < 1e-9)
    // The envelope reaches about a thousandth of the distance at the duration.
    const at = spring.step(s, -100, 0, duration / 1000)
    assert.ok(Math.abs(at.x) < 1.5, `${duration}/${bounce}: ${at.x}`)
    assert.ok(Math.abs(spring.step(s, -100, 0, duration / 4000).x) > 10)
  }
})

test("a bouncing spring overshoots, an overdamped one does not", () => {
  const bouncy = spring.fromDuration(800, 0.2)
  let peak = -Infinity
  for (let t = 0; t < 1; t += 0.005) peak = Math.max(peak, spring.step(bouncy, -100, 0, t).x)
  // Damping ratio 0.8 overshoots by exp(-pi 0.8 / sqrt(1 - 0.64)), about 1.5 %.
  assert.ok(Math.abs(peak - 1.52) < 0.05, `overshoot ${peak}`)
  const stiff = { stiffness: 550, damping: 50, mass: 1 }
  for (let t = 0; t < 1; t += 0.005) assert.ok(spring.step(stiff, -100, 0, t).x <= 1e-9)
  assert.ok(spring.resting(spring.step(stiff, -100, 0, 1).x, 0, 0.01, 0.01))
})

test("velocity is the derivative of the offset", () => {
  const s = spring.fromDuration(500, 0.2)
  const h = 1e-5
  for (const t of [0.01, 0.1, 0.3]) {
    const numeric = (spring.step(s, -50, 20, t + h).x - spring.step(s, -50, 20, t - h).x) / (2 * h)
    assert.ok(Math.abs(numeric - spring.step(s, -50, 20, t).v) < 1e-3)
  }
})

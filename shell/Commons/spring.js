// Springs as Motion (framer-motion) runs them, so the Spotlight moves like the component it
// copies: a spring given by duration and bounce is turned into stiffness and damping the same
// way, then simulated exactly, with the velocity carried over when a new target interrupts it.

const SAFE_MIN = 0.001

function angularFrequency(undamped, ratio) {
  return undamped * Math.sqrt(1 - ratio * ratio)
}

// Motion's findSpring: the undamped frequency whose envelope has decayed to SAFE_MIN after
// `duration` ms, found by Newton's method; bounce 0 is critically damped.
function fromDuration(duration, bounce, mass) {
  const m = mass || 1
  const ratio = Math.min(1, Math.max(0.05, 1 - bounce))
  const seconds = Math.min(10, Math.max(0.01, duration / 1000))
  let envelope, derivative
  if (ratio < 1) {
    envelope = undamped => {
      const decay = undamped * ratio
      return SAFE_MIN - (decay / angularFrequency(undamped, ratio)) * Math.exp(-decay * seconds)
    }
    derivative = undamped => {
      const decay = undamped * ratio
      const e = ratio * ratio * undamped * undamped * seconds
      const g = angularFrequency(undamped * undamped, ratio)
      const factor = -envelope(undamped) + SAFE_MIN > 0 ? -1 : 1
      return (factor * (-e * Math.exp(-decay * seconds))) / g
    }
  } else {
    envelope = undamped => -SAFE_MIN + Math.exp(-undamped * seconds) * (undamped * seconds + 1)
    derivative = undamped => Math.exp(-undamped * seconds) * (-undamped * seconds * seconds)
  }
  let undamped = 5 / seconds
  for (let i = 1; i < 12; i++) undamped = undamped - envelope(undamped) / derivative(undamped)
  if (!isFinite(undamped)) return { stiffness: 100, damping: 10, mass: m }
  const stiffness = undamped * undamped * m
  return { stiffness, damping: ratio * 2 * Math.sqrt(m * stiffness), mass: m }
}

// Offset from the target and velocity `t` seconds after starting at offset `x0` with velocity
// `v0`, for a spring { stiffness, damping, mass }.
function step(spring, x0, v0, t) {
  const w0 = Math.sqrt(spring.stiffness / spring.mass)
  const ratio = spring.damping / (2 * Math.sqrt(spring.stiffness * spring.mass))
  if (ratio < 1) {
    const wd = w0 * Math.sqrt(1 - ratio * ratio)
    const a = x0
    const b = (v0 + ratio * w0 * x0) / wd
    const decay = Math.exp(-ratio * w0 * t)
    const cos = Math.cos(wd * t)
    const sin = Math.sin(wd * t)
    const x = decay * (a * cos + b * sin)
    const v = -ratio * w0 * x + decay * (-a * wd * sin + b * wd * cos)
    return { x, v }
  }
  if (ratio === 1) {
    const b = v0 + w0 * x0
    const decay = Math.exp(-w0 * t)
    return { x: decay * (x0 + b * t), v: decay * (b - w0 * (x0 + b * t)) }
  }
  const s = w0 * Math.sqrt(ratio * ratio - 1)
  const r1 = -ratio * w0 + s
  const r2 = -ratio * w0 - s
  const c2 = (v0 - r1 * x0) / (r2 - r1)
  const c1 = x0 - c2
  return { x: c1 * Math.exp(r1 * t) + c2 * Math.exp(r2 * t), v: c1 * r1 * Math.exp(r1 * t) + c2 * r2 * Math.exp(r2 * t) }
}

// Motion stops a spring once it is this close and this slow (in the animated unit, per second).
function resting(x, v, restDelta, restSpeed) {
  return Math.abs(x) <= restDelta && Math.abs(v) <= restSpeed
}

if (typeof module !== "undefined") module.exports = { fromDuration, step, resting }

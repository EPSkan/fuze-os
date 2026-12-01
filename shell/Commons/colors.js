// `t` of the way from one theme color to another (0 to 1), both "#aarrggbb" as the shell gets them.
function mix(from, to, t) {
  const [a, b] = [from, to].map(color => color.slice(1).match(/../g).map(pair => parseInt(pair, 16)))
  return "#" + a.map((channel, i) => Math.round(channel + (b[i] - channel) * t).toString(16).padStart(2, "0")).join("")
}

if (typeof module !== "undefined") module.exports = { mix }

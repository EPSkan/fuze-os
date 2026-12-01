const test = require("node:test")
const assert = require("node:assert/strict")
const wallpaper = require("../../../shell/Commons/wallpaper.js")

const left = { name: "DP-1", description: "MSI MAG 27CQ6F" }
const right = { name: "DP-2", description: "ASUS PG27AQN" }

test("one wallpaper everywhere, or per mode", () => {
  const appearance = { mode: "dark", wallpaper: "/w/day.jpg", wallpaper_dark: "/w/night.mp4" }
  assert.equal(wallpaper.desktopFile(appearance, left), "/w/day.jpg")
  assert.equal(wallpaper.desktopFile({ ...appearance, wallpaper_per_mode: true }, left), "/w/night.mp4")
  assert.equal(wallpaper.desktopFile({ mode: "light" }, left), "")
})

test("a listed screen shows its own, the others the shared one", () => {
  const appearance = {
    mode: "light", wallpaper: "/w/day.jpg", wallpaper_per_screen: true,
    wallpaper_screens: [{ output: "MSI MAG 27CQ6F", wallpaper: "/w/sea.jpg", wallpaper_dark: "" }],
  }
  assert.equal(wallpaper.desktopFile(appearance, left), "/w/sea.jpg")
  assert.equal(wallpaper.desktopFile(appearance, right), "/w/day.jpg")
  assert.equal(wallpaper.desktopFile({ ...appearance, wallpaper_per_screen: false }, left), "/w/day.jpg")
  assert.equal(wallpaper.desktopFile({ ...appearance, wallpaper_screens: [{ output: "DP-2", wallpaper: "/w/x.png" }] }, right), "/w/x.png")
})

test("the lock screen follows the desktop unless it has its own", () => {
  const appearance = { mode: "light", wallpaper: "/w/day.jpg" }
  assert.equal(wallpaper.lockFile(appearance, {}, left), "/w/day.jpg")
  assert.equal(wallpaper.lockFile(appearance, { wallpaper_same: false, wallpaper: "" }, left, "/m/tholos"), "/m/tholos/light.jpg")
  assert.equal(wallpaper.lockFile({ mode: "dark" }, {}, left, "/m/tholos"), "/m/tholos/dark.jpg")
})

test("a shipped pair follows the mode by itself", () => {
  const pair = "/usr/share/fuze/wallpapers/1-stairs"
  assert.equal(wallpaper.desktopFile({ mode: "light", wallpaper: pair }, left), pair + "/light.jpg")
  assert.equal(wallpaper.desktopFile({ mode: "dark", wallpaper: pair }, left), pair + "/dark.jpg")
  assert.equal(wallpaper.lockFile({ mode: "dark" }, { wallpaper_same: false, wallpaper: pair }, left), pair + "/dark.jpg")
  // The lock screen shows what the desktop shows, in either mode.
  for (const mode of ["light", "dark"]) {
    const appearance = { mode, wallpaper: pair }
    assert.equal(wallpaper.lockFile(appearance, {}, left), wallpaper.desktopFile(appearance, left))
  }
  assert.equal(wallpaper.variant("/w/sea.jpg", true), "/w/sea.jpg")
})

test("the defaults name a shipped pair, and a screen's empty choice shows the shared one", () => {
  const appearance = {
    mode: "dark", wallpaper: "4-tholos", wallpaper_dark: "4-tholos", wallpaper_per_mode: true, wallpaper_per_screen: true,
    wallpaper_screens: [{ output: "DP-1", wallpaper: "/w/sea.jpg", wallpaper_dark: "" }],
  }
  assert.equal(wallpaper.desktopFile(appearance, left, "/m"), "/m/4-tholos/dark.jpg")
  assert.equal(wallpaper.desktopFile({ ...appearance, mode: "light" }, left, "/m"), "/w/sea.jpg")
  assert.equal(wallpaper.lockFile({ ...appearance, mode: "light" }, {}, right, "/m/4-tholos", "/m"), "/m/4-tholos/light.jpg")
})

const test = require("node:test")
const assert = require("node:assert/strict")
const model = require("../../../shell/Island/model.js")

test("island mode follows urgency", () => {
  const all = { authenticating: true, launcherOpen: true, osd: true, notification: true, openPad: "music", mediaOpen: true, centerOpen: true }
  assert.equal(model.mode(all), "polkit")
  assert.equal(model.mode({ ...all, authenticating: false }), "launcher")
  assert.equal(model.mode({ ...all, authenticating: false, launcherOpen: false }), "center")
  assert.equal(model.mode({ ...all, authenticating: false, launcherOpen: false, centerOpen: false }), "osd")
  assert.equal(model.mode({ notification: true, activity: true }), "notification")
  assert.equal(model.mode({ activity: true, openPad: "music" }), "activity")
  assert.equal(model.mode({ notification: true, openPad: "music" }), "notification")
  assert.equal(model.mode({ openPad: "music", mediaOpen: true }), "pads")
  assert.equal(model.mode({ mediaOpen: true }), "media")
  assert.equal(model.mode({}), "idle")
})

test("island keyboard: typing states take it all, open panels on demand, rest none", () => {
  assert.equal(model.keyboard("launcher", false, false), "exclusive")
  assert.equal(model.keyboard("polkit", false, false), "exclusive")
  assert.equal(model.keyboard("idle", true, false), "exclusive")
  assert.equal(model.keyboard("notification", false, false), "onDemand")
  assert.equal(model.keyboard("idle", false, true), "onDemand")
  assert.equal(model.keyboard("idle", false, false), "none")
  assert.equal(model.keyboard("osd", false, false), "none")
})

test("island clicks elsewhere close the launcher, history, track and status card only", () => {
  for (const mode of ["launcher", "center", "media"]) assert.equal(model.catchesClicks(mode, false), true)
  for (const mode of ["idle", "osd", "notification", "pads", "polkit"]) assert.equal(model.catchesClicks(mode, false), false)
  assert.equal(model.catchesClicks("idle", true), true)
})

test("field parks when the launcher closes under the pointer, until the pointer leaves", () => {
  let isParked = model.parked(false, "launcher", "idle", true)
  assert.equal(isParked, true)
  assert.equal(model.hoverTyping("idle", true, isParked), false)
  isParked = model.parked(isParked, "idle", "idle", false)
  assert.equal(isParked, false)
  assert.equal(model.hoverTyping("idle", true, isParked), true)
  assert.equal(model.parked(false, "launcher", "idle", false), false)
  assert.equal(model.parked(false, "idle", "launcher", true), false)
  assert.equal(model.hoverTyping("osd", true, false), false)
})

test("leaving: typed launcher stays", () => {
  assert.deepEqual(model.closedOnLeave("launcher", ""), { media: true, center: false, launcher: true })
  assert.equal(model.closedOnLeave("launcher", "fir").launcher, false)
  assert.equal(model.closedOnLeave("center", "").center, true)
})

test("notification timeout: critical stays, sender wins, setting otherwise", () => {
  assert.equal(model.notificationTimeout("Critical", 3000, 5), 0)
  assert.equal(model.notificationTimeout("Normal", 3000, 5), 3000)
  assert.equal(model.notificationTimeout("Normal", -1, 5), 5000)
  assert.equal(model.notificationTimeout("Low", 0, 8), 8000)
})

test("brightness level from brightnessctl", () => {
  assert.equal(model.parseBrightness("intel_backlight,backlight,120,47%,255\n"), 0.47)
  assert.equal(model.parseBrightness(""), -1)
})

test("pad name comes from a special workspace only", () => {
  assert.equal(model.padFromWorkspace("special:music"), "music")
  assert.equal(model.padFromWorkspace("3"), "")
  assert.equal(model.padFromWorkspace(undefined), "")
})

test("pad items carry their app and mark the open one", () => {
  const pads = [{ name: "spotify", app: "spotify" }, { name: "discord", app: "discord" }]
  assert.deepEqual(model.padItems(pads, "discord"), [
    { name: "spotify", app: "spotify", active: false },
    { name: "discord", app: "discord", active: true },
  ])
})

test("a pad freed into the tiling leaves the row", () => {
  const pads = [{ name: "spotify", app: "spotify" }, { name: "discord", app: "discord" }]
  assert.deepEqual(model.padItems(pads, "discord", ["fuze-minimized:1", "fuze-freed:spotify"]), [
    { name: "discord", app: "discord", active: true },
  ])
})

test("apps rank by prefix, word start, substring, then metadata", () => {
  const apps = [
    { name: "Text Editor", keywords: ["notes"] },
    { name: "Terminal" },
    { name: "Files", genericName: "File Manager" },
    { name: "Fonts", noDisplay: true },
    { name: "Settings" },
  ]
  const names = query => model.rankApps(apps, query, 10).map(app => app.name)
  assert.deepEqual(names("te"), ["Terminal", "Text Editor"])
  assert.deepEqual(names("ed"), ["Text Editor"])
  assert.deepEqual(names("manager"), ["Files"])
  assert.deepEqual(names("notes"), ["Text Editor"])
  assert.deepEqual(names(""), ["Files", "Settings", "Terminal", "Text Editor"])
  assert.deepEqual(model.rankApps(apps, "", 2).length, 2)
})

test("search ignores case and accents", () => {
  const apps = [{ name: "Réglages", keywords: ["Préférences"] }, { name: "Éditeur de texte" }]
  const names = query => model.rankApps(apps, query, 10).map(app => app.name)
  assert.deepEqual(names("regl"), ["Réglages"])
  assert.deepEqual(names("REGLAGES"), ["Réglages"])
  assert.deepEqual(names("edit"), ["Éditeur de texte"])
  assert.deepEqual(names("preference"), ["Réglages"])
  assert.equal(model.contains("Café crème", "cafe CREME"), true)
  assert.equal(model.contains("Café", "thé"), false)
})

test("launcher lists apps; a system action only for its whole name", () => {
  const actions = [{ id: "restart", name: "Redémarrer", keywords: ["reboot", "restart"] }, { id: "power", name: "Shut down" }]
  const apps = [{ id: "files", name: "Files" }, { id: "foot", name: "Foot" }, { id: "term", name: "Terminal" }]
  const names = query => model.launcherResults(actions, apps, query, 4, []).map(entry => entry.name)
  assert.deepEqual(names(""), ["Files", "Foot", "Terminal"])
  assert.deepEqual(names("re"), [])
  assert.deepEqual(names("restart"), ["Redémarrer"])
  assert.deepEqual(names("redemarrer"), ["Redémarrer"])
  assert.deepEqual(names(" Shut Down "), ["Shut down"])
  assert.deepEqual(names("f"), ["Files", "Foot"])
})

test("apps listed as hidden never show", () => {
  const apps = [{ id: "bssh", name: "Avahi SSH" }, { id: "foot", name: "Foot" }]
  assert.deepEqual(model.rankApps(apps, "", 10, ["bssh"]).map(app => app.id), ["foot"])
})

test("slider: pointer position and scrolling, clamped", () => {
  assert.equal(model.sliderValue(50, 200), 0.25)
  assert.equal(model.sliderValue(-5, 200), 0)
  assert.equal(model.sliderValue(500, 200), 1)
  assert.equal(model.sliderValue(5, 0), 0)
  assert.equal(model.wheelLevel(0.5, 120, 0), 0.55)
  assert.equal(model.wheelLevel(0.5, -240, 0), 0.4)
  assert.equal(model.wheelLevel(0.5, 0, 30), 0.6)
  assert.equal(model.wheelLevel(0.98, 120, 0), 1)
  assert.equal(model.wheelLevel(0.01, 0, -30), 0)
})

test("notifications: the newest takes the island, a critical one comes back after it", () => {
  const critical = n => n.urgency === "Critical"
  const old = { urgency: "Normal" }
  const alarm = { urgency: "Critical" }
  const latest = { urgency: "Normal" }
  assert.deepEqual(model.bannersWith([], old, critical), [old])
  assert.deepEqual(model.bannersWith([old], latest, critical), [latest])
  assert.deepEqual(model.bannersWith([alarm, old], latest, critical), [latest, alarm])
})

test("notifications: do not disturb, grouping, history limit", () => {
  assert.equal(model.shouldShow("Normal", false), true)
  assert.equal(model.shouldShow("Normal", true), false)
  assert.equal(model.shouldShow("Critical", true), true)
  const mail1 = { appName: "Mail", time: 1 }
  const chat = { appName: "Chat", time: 2 }
  const mail2 = { appName: "Mail", time: 3 }
  assert.deepEqual(model.groupByApp([mail1, chat, mail2]), [
    { app: "Mail", entries: [mail2, mail1] },
    { app: "Chat", entries: [chat] },
  ])
  assert.deepEqual(model.groupByApp(undefined), [])
  assert.deepEqual(model.overflow([mail1, chat, mail2], 2), [mail1])
  assert.deepEqual(model.overflow([mail1], 2), [])
})

test("clipboard takes focus and closes on outside clicks", () => {
  assert.equal(model.mode({ clipboardOpen: true, notification: true }), "clipboard")
  assert.equal(model.keyboard("clipboard", false, false), "exclusive")
  assert.equal(model.catchesClicks("clipboard", false), true)
})

// The island after a run of events from rest, and its mode as the bar computes it.
const island = events => events.reduce((state, [event, value]) => model.next(state, event, value), model.rest)
const modeOf = (state, alerts) => model.mode(Object.assign({
  launcherOpen: state.open === "launcher",
  clipboardOpen: state.open === "clipboard",
  centerOpen: state.open === "center",
  mediaOpen: state.open === "media",
}, alerts))
const keys = (state, alerts) => {
  const mode = modeOf(state, alerts)
  return model.keyboard(mode, model.hoverTyping(mode, state.field, state.parked), state.open === "control")
}

test("island: one thing open at a time, the last one asked for", () => {
  let state = island([["status", "network"], ["toggle", "launcher"]])
  assert.equal(state.open, "launcher")
  state = model.next(state, "open", "center")
  assert.equal(state.open, "center")
  state = model.next(state, "status", "calendar")
  assert.deepEqual([state.open, state.tab], ["control", "calendar"])
  assert.equal(model.next(state, "status", "network").open, "control")
  assert.equal(model.next(state, "status", "calendar").open, "")
  assert.equal(model.next(state, "close", "launcher").open, "control")
  assert.equal(model.next(state, "close").open, "")
})

// c83ed50: the password prompt lost its keys to the open status card.
test("island: one shape holds the keys, a password prompt before the card", () => {
  const state = island([["status", "network"]])
  assert.equal(model.keyHolder(state, modeOf(state)), "control")
  assert.equal(model.keyHolder(state, modeOf(state, { authenticating: true })), "island")
  const closed = model.next(state, "status", "network")
  assert.equal(model.keyHolder(closed, modeOf(closed, { notification: true })), "island")
  assert.equal(model.keyHolder(closed, modeOf(closed)), "")
})

// 39518db: the field under the pointer takes the keyboard before the first key, not after it.
test("island: the field takes the keyboard on hover, typing opens the launcher", () => {
  let state = island([["inside", true], ["field", true]])
  assert.equal(keys(state), "exclusive")
  assert.equal(model.keyHolder(state, modeOf(state)), "field")
  state = model.next(state, "type", "g")
  assert.deepEqual([state.open, state.query], ["launcher", "g"])
  assert.equal(keys(island([["field", true], ["field", false]])), "none")
})

// b4d2db5: launching from hover typing must let the keyboard go, or the app cannot take focus.
test("island: launching under the pointer releases the keyboard until the pointer leaves", () => {
  let state = island([["inside", true], ["field", true], ["type", "g"], ["type", "gh"]])
  assert.equal(keys(state), "exclusive")
  state = model.next(state, "close", "launcher")
  assert.deepEqual([state.open, state.query], ["", ""])
  assert.equal(keys(state), "none")
  state = island([["inside", true], ["field", true], ["type", "g"], ["close"]])
  assert.equal(keys(state), "none")
  state = model.next(model.next(state, "field", false), "field", true)
  assert.equal(keys(state), "exclusive")
})

// e1acdd4: the pointer coming back before the leave delay ends keeps what is open.
test("island: leaving closes an empty search, coming back in time keeps it", () => {
  let state = island([["inside", true], ["field", true], ["open", "launcher"], ["field", false], ["inside", false], ["inside", true], ["leave"]])
  assert.equal(state.open, "launcher")
  state = model.next(model.next(state, "inside", false), "leave")
  assert.equal(state.open, "")
  assert.equal(island([["open", "launcher"], ["type", "fir"], ["leave"]]).open, "launcher")
  assert.equal(island([["open", "media"], ["leave"]]).open, "")
  assert.equal(island([["status", "calendar"], ["leave"]]).open, "control")
  assert.equal(island([["toggle", "clipboard"], ["leave"]]).open, "clipboard")
})

test("island: a notification during a search waits, the field keeps what was typed", () => {
  const state = island([["toggle", "launcher"], ["type", "fir"]])
  assert.equal(modeOf(state, { notification: true }), "launcher")
  assert.equal(state.query, "fir")
  assert.equal(model.next(state, "open", "clipboard").query, "")
  assert.equal(island([["toggle", "clipboard"], ["type", "x"]]).open, "clipboard")
})

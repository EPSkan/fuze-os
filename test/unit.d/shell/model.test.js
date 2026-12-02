const test = require("node:test")
const assert = require("node:assert/strict")
const model = require("../../../shell/Island/model.js")

test("island mode follows urgency", () => {
  const all = { authenticating: true, launcherOpen: true, osd: true, notification: true, openPad: "music", centerOpen: true }
  assert.equal(model.mode(all), "polkit")
  assert.equal(model.mode({ ...all, authenticating: false }), "launcher")
  assert.equal(model.mode({ ...all, authenticating: false, launcherOpen: false }), "center")
  assert.equal(model.mode({ ...all, authenticating: false, launcherOpen: false, centerOpen: false }), "osd")
  assert.equal(model.mode({ notification: true, activity: true }), "notification")
  assert.equal(model.mode({ activity: true, openPad: "music" }), "activity")
  assert.equal(model.mode({ notification: true, openPad: "music" }), "notification")
  assert.equal(model.mode({ openPad: "music" }), "pads")
  assert.equal(model.mode({}), "idle")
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

// The island after a run of events from rest, and its mode as the bar computes it.
const island = events => events.reduce((state, [event, value]) => model.next(state, event, value), model.rest)
const modeOf = (state, alerts) => model.mode(Object.assign({
  homeOpen: state.open === "home",
  launcherOpen: state.open === "launcher",
  clipboardOpen: state.open === "clipboard",
  centerOpen: state.open === "center",
  controlOpen: state.open === "control",
}, alerts))

test("a click or the shortcut opens the panel, again closes it", () => {
  assert.equal(island([["toggle", "home"]]).open, "home")
  assert.equal(island([["toggle", "home"], ["toggle", "home"]]).open, "")
  assert.equal(island([["toggle", "home"], ["type", "fi"], ["toggle", "home"]]).open, "")
})
test("typing searches, an emptied field is the panel again", () => {
  assert.equal(island([["toggle", "home"], ["type", "fi"]]).open, "launcher")
  const emptied = island([["toggle", "home"], ["type", "fi"], ["type", ""]])
  assert.equal(emptied.open, "home")
  assert.equal(emptied.query, "")
})
test("typing while closed changes nothing", () => {
  assert.deepEqual(island([["type", "fi"]]), model.rest)
})
test("a button opens its section, back returns to the panel, escape closes", () => {
  const sound = island([["toggle", "home"], ["status", "sound"]])
  assert.deepEqual([sound.open, sound.tab], ["control", "sound"])
  assert.equal(island([["toggle", "home"], ["status", "sound"], ["back"]]).open, "home")
  assert.equal(island([["toggle", "home"], ["open", "center"], ["back"]]).open, "home")
  assert.equal(island([["toggle", "home"], ["status", "sound"], ["close"]]).open, "")
  assert.equal(island([["back"]]).open, "")
})
test("one thing open at a time, a close meant for another leaves it", () => {
  const state = island([["toggle", "home"], ["status", "network"], ["toggle", "clipboard"]])
  assert.equal(state.open, "clipboard")
  assert.equal(model.next(state, "close", "launcher").open, "clipboard")
  assert.equal(model.next(state, "toggle", "clipboard").open, "")
})
test("the clipboard keeps what is typed as its filter", () => {
  const state = island([["toggle", "home"], ["open", "clipboard"], ["type", "abc"]])
  assert.deepEqual([state.open, state.query], ["clipboard", "abc"])
})
test("what the user opened beats a level or a notification, a password beats all", () => {
  assert.equal(model.mode({ homeOpen: true, osd: true, notification: true }), "home")
  assert.equal(model.mode({ controlOpen: true, osd: true }), "control")
  assert.equal(model.mode({ clipboardOpen: true, notification: true }), "clipboard")
  assert.equal(model.mode({ homeOpen: true, authenticating: true }), "polkit")
  assert.equal(model.mode({ osd: true, notification: true }), "osd")
})
test("the keyboard: all of it to type, on demand to click, none at rest", () => {
  for (const mode of ["polkit", "home", "launcher", "clipboard"]) assert.equal(model.keyboard(mode), "exclusive")
  for (const mode of ["center", "control", "notification"]) assert.equal(model.keyboard(mode), "onDemand")
  for (const mode of ["idle", "osd", "pads", "activity"]) assert.equal(model.keyboard(mode), "none")
})
test("a click elsewhere closes whatever is open, nothing at rest", () => {
  assert.equal(model.catchesClicks(island([["toggle", "home"]])), true)
  assert.equal(model.catchesClicks(model.rest), false)
})
test("a notification during a search waits, the field keeps what was typed", () => {
  const state = island([["toggle", "home"], ["type", "fir"]])
  assert.equal(modeOf(state, { notification: true }), "launcher")
  assert.equal(state.query, "fir")
  assert.equal(model.next(state, "open", "clipboard").query, "")
})

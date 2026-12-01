const test = require("node:test")
const assert = require("node:assert/strict")
const dock = require("../../../shell/Dock/dock.js")

test("animation targets use output-local logical icon rectangles on all Dock edges", () => {
  const slots = [{ windows: ["ab", "0xcd", "invalid\"id"], x: 10, y: 20, size: 64 }]
  const target = (edge, enabled = true) => dock.animationTargets("Virtual-2", slots, edge,
    1280, 720, 400, 300, enabled, 550, true)
  assert.match(target("bottom"), /\["0xab"\]=\{10,440,64,64\}/)
  assert.match(target("left"), /\["0xcd"\]=\{10,20,64,64\}/)
  assert.match(target("right"), /\["0xab"\]=\{890,20,64,64\}/)
  assert.doesNotMatch(target("bottom"), /invalid/)
  assert.equal(target("bottom", false), 'fuze.windows.targets("Virtual-2",{},0,550,true)')
  assert.equal(dock.animationTargets("Virtual-1", [{ windows: ["1"], x: -80, y: 760, size: 48 }],
    "left", 1280, 720, 400, 720, true, 550, false),
    'fuze.windows.targets("Virtual-1",{["0x1"]={0,672,48,48}},1,550,false)')
})

const apps = [
  { id: "org.gnome.Nautilus", name: "Files", icon: "org.gnome.Nautilus", class: "org.gnome.Nautilus" },
  { id: "foot", name: "Foot", icon: "foot", class: "foot" },
  { id: "brave-browser", name: "Brave", icon: "brave", class: "Brave-browser" },
  { id: "be.fuze.Settings", name: "Settings", icon: "be.fuze.Settings", class: "be.fuze.Settings" },
]

test("an app a pad holds is that pad's", () => {
  const pads = [{ name: "files", app: "org.gnome.Nautilus", class: "org.gnome.Nautilus" }]
  assert.equal(dock.padOf("org.gnome.Nautilus", pads), "files")
  assert.equal(dock.padOf("foot", pads), "")
  assert.equal(dock.padOf("foot", undefined), "")
})

test("a window finds its app only by its declared id or window class", () => {
  assert.equal(dock.appFor("foot", apps).id, "foot")
  assert.equal(dock.appFor("brave-browser", apps).id, "brave-browser")
  assert.equal(dock.appFor("Brave-browser", apps).id, "brave-browser")
  assert.equal(dock.appFor("md.obsidian.Obsidian", [{ id: "obsidian", class: "obsidian" }]), null)
  assert.equal(dock.appFor("nautilus", apps), null)
  assert.equal(dock.appFor("org.gnome.Nautilus", apps).id, "org.gnome.Nautilus")
  assert.equal(dock.appFor("unknown", apps), null)
  assert.equal(dock.appFor("", apps), null)
})

test("a shared window class or suffix never chooses another application's dock item", () => {
  const entries = [{ id: "org.one.Editor", class: "editor" }, { id: "org.two.Editor", class: "editor" }]
  for (const id of ["editor", "Editor", "org.three.Editor", "org.one.editor"])
    assert.equal(dock.appFor(id, entries), null)
  assert.equal(dock.appFor("org.two.Editor", entries).id, "org.two.Editor")
})

test("pinned apps first, in order, then open apps; uninstalled pins are left out", () => {
  const windows = [
    { appId: "Brave-browser", title: "Mail", activated: true },
    { appId: "foot", title: "~" },
    { appId: "foot", title: "build" },
    { appId: "xterm", title: "x" },
  ]
  const list = dock.items(["foot", "gone.app", "org.gnome.Nautilus"], apps, windows, true, ["brave-browser", "xterm"], "")
  assert.deepEqual(list.map(item => item.id), ["foot", "org.gnome.Nautilus", "brave-browser", "xterm"])
  assert.deepEqual(list.map(item => item.running), [true, false, true, true])
  assert.deepEqual(list.map(item => item.pinned), [true, true, false, false])
  assert.equal(list[0].windows.length, 2)
  assert.equal(list[2].focused, true)
  assert.equal(list[3].name, "xterm")
})

test("without running apps, only pinned ones show, still marked running", () => {
  const list = dock.items(["foot"], apps, [{ appId: "foot" }, { appId: "brave-browser" }], false)
  assert.deepEqual(list.map(item => [item.id, item.running]), [["foot", true]])
})

test("magnification is full under the pointer and fades out by the reach", () => {
  assert.equal(dock.scale(0, 1.6, 2.5), 1.6)
  assert.equal(dock.scale(2.5, 1.6, 2.5), 1)
  assert.equal(dock.scale(null, 1.6, 2.5), 1)
  assert.equal(dock.scale(0, 1, 2.5), 1)
  const half = dock.scale(1.25, 1.6, 2.5)
  assert.ok(Math.abs(half - 1.3) < 1e-9)
  assert.ok(dock.scale(0.5, 1.6, 2.5) > dock.scale(1, 1.6, 2.5))
})

test("a click opens, brings forward, then cycles the app's windows", () => {
  assert.deepEqual(dock.clickTarget({ windows: [] }), { action: "launch" })
  const a = { title: "a" }, b = { title: "b", activated: true }, c = { title: "c" }
  assert.equal(dock.clickTarget({ windows: [a, c] }).window, a)
  assert.equal(dock.clickTarget({ windows: [a, b, c] }).window, c)
  assert.equal(dock.clickTarget({ windows: [a, c, { title: "d", activated: true }] }).window, a)
})

test("the menu lists windows, then actions, and quit only for a running app", () => {
  const tr = { new: "New window", pin: "Keep in Dock", login: "Open at Login", quit: "Quit", quitAll: "Close All Windows" }
  const idle = dock.menu({ id: "foot", name: "Foot", pinned: true, running: false, windows: [] }, ["foot"], tr)
  assert.deepEqual(idle.map(entry => entry.id), ["new", "pin", "login"])
  assert.equal(idle[1].checked, true)
  assert.equal(idle[2].checked, true)
  const busy = dock.menu({ id: "foot", name: "Foot", pinned: false, running: true, windows: [{ title: "~", activated: true }, { title: "" }] }, [], tr)
  assert.deepEqual(busy.map(entry => entry.id), ["window", "window", "separator", "new", "pin", "login", "separator", "quit"])
  assert.equal(busy[1].label, "Foot")
  assert.equal(busy.at(-1).label, "Close All Windows")
})

test("scrolling cycles both ways, wraps, and never launches an idle app", () => {
  const a = { title: "a", activated: true }, b = { title: "b" }, c = { title: "c" }
  const item = { windows: [a, b, c] }
  const delta = y => ({ x: 0, y })
  assert.equal(dock.scrollTarget(item, 0, delta(0), delta(-120)).window, b)
  assert.equal(dock.scrollTarget(item, 0, delta(0), delta(120)).window, c)
  assert.deepEqual(dock.scrollTarget({ windows: [] }, 0, delta(0), delta(-120)), { pending: 0 })
  assert.deepEqual(dock.scrollTarget({ windows: [a] }, 0, delta(0), delta(-120)), { pending: 0 })
})

test("trackpad scrolling waits for a step and cancels it on reversal", () => {
  const a = { activated: true }, b = {}
  const item = { windows: [a, b] }, angle = { x: 0, y: 0 }
  assert.deepEqual(dock.scrollTarget(item, 0, { x: 0, y: -10 }, angle), { pending: 10 })
  assert.equal(dock.scrollTarget(item, 30, { x: 0, y: -10 }, angle).window, b)
  assert.deepEqual(dock.scrollTarget(item, 30, { x: 0, y: 10 }, angle), { pending: -10 })
  assert.equal(dock.scrollTarget(item, 0, { x: 40, y: 0 }, angle).window, b)
})

test("every window stays reachable in the menu, including those before the focused one", () => {
  const labels = { new: "n", pin: "p", login: "l", quit: "q", quitAll: "qa" }
  const windows = [0, 1, 2, 3, 4].map(n => ({ title: "w" + n, activated: n === 4 }))
  const entries = dock.menu({ id: "foot", name: "Foot", pinned: true, running: true, windows }, [], labels)
  assert.deepEqual(entries.filter(entry => entry.id === "window").map(entry => entry.index), [0, 1, 2, 3, 4])
  assert.equal(entries.filter(entry => entry.id === "window" && entry.checked).length, 1)
})

test("the dock shows on every screen, the focused one, the main one or the chosen ones", () => {
  const screen = { name: "DP-1", description: "Dell U2723QE" }
  assert.equal(dock.shownOn("all", [], screen, "HDMI-A-1", false), true)
  assert.equal(dock.shownOn("focused", [], screen, "DP-1", false), true)
  assert.equal(dock.shownOn("focused", [], screen, "HDMI-A-1", true), false)
  assert.equal(dock.shownOn("main", [], screen, "", true), true)
  assert.equal(dock.shownOn("main", [], screen, "", false), false)
  assert.equal(dock.shownOn("chosen", ["Dell U2723QE"], screen, "", false), true)
  assert.equal(dock.shownOn("chosen", ["DP-1"], screen, "", false), true)
  assert.equal(dock.shownOn("chosen", [], screen, "", true), false)
})

test("open apps keep the order they were opened in, new ones on the right", () => {
  const w = id => ({ appId: id })
  let order = dock.byOpening([], [w("foot")], apps)
  order = dock.byOpening(order, [w("foot"), w("Brave-browser")], apps)
  assert.deepEqual(order, ["foot", "brave-browser"])
  // Listed in another order by the compositor, the dock keeps the opening order.
  order = dock.byOpening(order, [w("Brave-browser"), w("foot"), w("xterm")], apps)
  assert.deepEqual(order, ["foot", "brave-browser", "xterm"])
  order = dock.byOpening(order, [w("xterm"), w("Brave-browser")], apps)
  assert.deepEqual(order, ["brave-browser", "xterm"])
  const list = dock.items([], apps, [w("xterm"), w("Brave-browser")], true, order, "")
  assert.deepEqual(list.map(item => item.id), ["brave-browser", "xterm"])
})

test("pinned apps, then open apps, then the trash", () => {
  const list = dock.items(["foot"], apps, [{ appId: "brave-browser" }], true, ["brave-browser"], "Trash")
  assert.deepEqual(list.map(item => item.id), ["foot", "brave-browser", "trash"])
  assert.equal(list[2].trash, true)
  assert.equal(list[2].icon, "user-trash")
})

test("the name goes to the icon nearest the pointer", () => {
  assert.equal(dock.nearest([0.5, 1.5, 2.75], 1.4), 1)
  assert.equal(dock.nearest([0.5, 1.5, 2.75], 2.9), 2)
  assert.equal(dock.nearest([0.5, 1.5, 3.5], 2.4), 1)
  assert.equal(dock.nearest([0.5, 1.5, 3.5], 2.6), 2)
  assert.equal(dock.nearest([0.5], null), -1)
  assert.equal(dock.nearest([], 1), -1)
})

test("a launch waits for its window or the guard time, so a burst of clicks opens one window", () => {
  const list = [{ id: "foot", running: true }, { id: "brave-browser", running: false }]
  assert.deepEqual(dock.stillLaunching({ foot: 0, "brave-browser": 900 }, list, 1000, 3000), { "brave-browser": 900 })
  assert.deepEqual(dock.stillLaunching({ "brave-browser": 900 }, list, 5000, 3000), {})
})

test("the row moves back by what grew before the pointer, so the icon stays under it", () => {
  const centers = [0.5, 1.5, 2.5]
  assert.equal(dock.growthBefore(centers, [1.2, 1.6, 1.2], 1.5), 0.2 + 0.3)
  assert.equal(dock.growthBefore(centers, [1.2, 1.6, 1.2], 3), 0.2 + 0.6 + 0.2)
  assert.equal(dock.growthBefore(centers, [1, 1, 1], null), 0)
})

test("the launcher brings forward only a window of the app it launches", () => {
  const entries = [{ id: "org.one.Editor", class: "editor" }, { id: "org.two.Editor", class: "editor" }]
  const toplevels = [{ appId: "editor" }, { appId: "org.two.Editor" }]
  assert.equal(dock.windowOf({ id: "org.one.Editor", startupClass: "editor" }, toplevels, entries), undefined)
  assert.equal(dock.windowOf({ id: "org.two.Editor", startupClass: "editor" }, toplevels, entries), toplevels[1])
})

// Quickshell reads StartupWMClass from [Desktop Entry] only, empty when the entry declares none.
for (const { case: name, apps: entries, window, expected } of require("./app-cases.json")) {
  test(`a window finds its app as fuze finds it: ${name}`, () => {
    const apps = entries.map(app => ({ id: app.id, class: app.class ?? "" }))
    assert.equal(dock.appFor(window, apps)?.id ?? null, expected)
  })
}

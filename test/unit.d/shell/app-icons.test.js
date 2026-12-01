const test = require("node:test")
const assert = require("node:assert/strict")
const icons = require("../../../shell/Commons/app-icons.js")

test("drawings use the complete desktop icon name or entry id, with exact case", () => {
  const names = new Set(["brave-desktop", "com.mitchellh.ghostty", "spotify", "obsidian"])
  assert.equal(icons.drawingName({ id: "brave-browser", icon: "brave-desktop" }, names), "brave-desktop")
  assert.equal(icons.drawingName({ id: "com.mitchellh.ghostty", icon: "/opt/ghostty.png" }, names), "com.mitchellh.ghostty")
  assert.equal(icons.drawingName({ id: "spotify", icon: "" }, names), "spotify")
  assert.equal(icons.drawingName({ id: "Obsidian", icon: "Obsidian" }, names), "")
})

test("paths, shared suffixes and similar names do not select unrelated drawings", () => {
  const names = new Set(["steam", "client", "orca", "obsidian", "brave"])
  for (const entry of [
    { id: "com.example.Client", icon: "nope" },
    { id: "com.valvesoftware.Steam", icon: "/opt/steam.png" },
    { id: "orca-ide", icon: "orca-ide" },
    { id: "com.example.Obsidian", icon: "/opt/obsidian.svg" },
    { id: "brave-browser", icon: "brave-browser-extra" },
    { id: "trash" },
  ]) assert.equal(icons.drawingName(entry, names), "")
})

test("a name no installed entry answers to never picks the pack drawing of that name", () => {
  const names = new Set(["orca", "orca-ide"])
  const installed = { "orca": { id: "orca-ide", icon: "orca-ide" } }
  assert.equal(icons.drawingName(icons.entryNamed(["orca"], () => null), names), "")
  assert.equal(icons.drawingName(icons.entryNamed(["", "orca"], name => installed[name]), names), "orca-ide")
  assert.deepEqual(icons.entryNamed(["nope", "Nope"], () => null, "dialog-information"), { icon: "dialog-information" })
})

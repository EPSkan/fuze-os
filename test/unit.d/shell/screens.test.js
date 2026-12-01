const test = require("node:test")
const assert = require("node:assert/strict")
const { identity } = require("../../../shell/Commons/screens.js")
const { shownOn } = require("../../../shell/Dock/dock.js")
const { desktopFile } = require("../../../shell/Commons/wallpaper.js")

for (const { case: name, screens, entries, expected } of require("./screen-cases.json")) {
  test(`the dock and the wallpaper name screens as fuze displays does: ${name}`, () => {
    const outputs = entries.map(entry => entry.name ?? entry.description)
    const appearance = {
      mode: "light", wallpaper_per_screen: true,
      wallpaper_screens: outputs.map((output, index) => ({ output, wallpaper: `/w/${index}.jpg` })),
    }
    screens.forEach((screen, index) => {
      const named = identity(screen.name, screens)
      assert.equal(shownOn("chosen", outputs, named, "", false), expected[index] !== null, screen.name)
      assert.equal(desktopFile(appearance, named), expected[index] === null ? "" : `/w/${expected[index]}.jpg`, screen.name)
    })
  })
}

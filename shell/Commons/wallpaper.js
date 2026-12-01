// Which wallpaper a screen shows, kept free of QML so Node can test it (test/unit.d/shell).

// Fuze's own wallpapers are folders holding light.jpg and dark.jpg: one choice that follows the
// mode, named alone for a folder of `wallpapers` (the defaults name one). A file is shown as it is.
function variant(file, dark, wallpapers) {
  if (!file || /\.[a-z0-9]+$/i.test(file)) return file || ""
  const folder = file.includes("/") ? file.replace(/\/$/, "") : `${wallpapers}/${file}`
  return folder + (dark ? "/dark.jpg" : "/light.jpg")
}

// The desktop's file for one screen ({ name, description }): its own with wallpaper_per_screen
// when listed (by connector, else by description) and set, else the one for every screen; the dark
// one in dark mode with wallpaper_per_mode.
function desktopFile(appearance, screen, wallpapers, dark = appearance.mode === "dark") {
  const screens = appearance.wallpaper_screens || []
  const own = appearance.wallpaper_per_screen
    ? screens.find(entry => entry.output === screen.name) ?? screens.find(entry => entry.output === screen.description)
    : undefined
  const key = appearance.wallpaper_per_mode && dark ? "wallpaper_dark" : "wallpaper"
  return variant(own?.[key] || appearance[key], dark, wallpapers)
}

// The lock and login screens': the desktop's, or their own; `fuze`, the theme's picture (a
// folder of Fuze's wallpapers), when they have none. A pair shows the side of the mode, as the
// desktop does: locking never changes the picture.
function lockFile(appearance, lock, screen, fuze, wallpapers) {
  const dark = appearance.mode === "dark"
  const file = (lock.wallpaper_same ?? true) ? desktopFile(appearance, screen, wallpapers) : variant(lock.wallpaper || "", dark)
  return file || variant(fuze, dark)
}

if (typeof module !== "undefined") module.exports = { desktopFile, lockFile, variant }

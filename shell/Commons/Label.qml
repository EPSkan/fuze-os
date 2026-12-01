import QtQuick

// The shell's text: the ui font at body size in the island's ink. A use sets only what differs.
Text {
  color: Settings.theme.color.island_text
  font.family: Settings.theme.font.ui
  font.pixelSize: Settings.theme.font.px.body
}

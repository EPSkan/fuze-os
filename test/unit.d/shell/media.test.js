const test = require("node:test")
const assert = require("node:assert/strict")
const media = require("../../../shell/Island/media.js")

const spotify = { dbusName: "org.mpris.MediaPlayer2.spotify", isPlaying: false, title: "Song" }
const firefox = { dbusName: "org.mpris.MediaPlayer2.firefox.instance1", isPlaying: true, title: "Video" }
const mirror = { dbusName: "org.mpris.MediaPlayer2.playerctld", isPlaying: true, title: "Video" }

test("player: playing wins, then the last one played, never playerctld", () => {
  assert.equal(media.pickPlayer([spotify, firefox, mirror], spotify.dbusName), firefox)
  assert.equal(media.pickPlayer([spotify, { ...firefox, isPlaying: false }], spotify.dbusName), spotify)
  assert.equal(media.pickPlayer([{ ...spotify, isPlaying: true }, firefox], spotify.dbusName).dbusName, spotify.dbusName)
  assert.equal(media.pickPlayer([mirror], ""), null)
  assert.equal(media.pickPlayer([{ ...spotify, title: "" }], ""), null)
  assert.equal(media.pickPlayer(undefined, ""), null)
})

test("artwork: local files and inline data, a web address only once fetched", () => {
  assert.equal(media.artworkSource("file:///tmp/cover.jpg"), "file:///tmp/cover.jpg")
  assert.equal(media.artworkSource("data:image/png;base64,AAAA", "Song"), "data:image/png;base64,AAAA")
  assert.equal(media.artworkSource("https://i.scdn.co/image/abc"), "")
  assert.equal(media.artworkSource("http://example.org/cover.jpg"), "")
  assert.equal(media.artworkSource(undefined), "")
  assert.equal(media.webArtwork("https://i.scdn.co/image/abc"), true)
  assert.equal(media.webArtwork("http://example.org/cover.jpg"), false)
  assert.equal(media.webArtwork("file:///tmp/cover.jpg"), false)
})

test("artwork: the track's key changes the address of one same file", () => {
  const first = media.artworkSource("file:///tmp/cover.jpg", "Song A")
  const second = media.artworkSource(first, "Song B")
  assert.notEqual(first, second)
  assert.equal(second, "file:///tmp/cover.jpg#Song%20B")
})

test("clock: minutes and seconds, hours past an hour", () => {
  assert.equal(media.clock(65), "1:05")
  assert.equal(media.clock(3725), "1:02:05")
  assert.equal(media.clock(undefined), "0:00")
})

test("progress", () => {
  assert.equal(media.progress(30, 120), 0.25)
  assert.equal(media.progress(30, 0), 0)
  assert.equal(media.progress(200, 120), 1)
})

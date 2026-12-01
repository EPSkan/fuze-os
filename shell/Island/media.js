// Media logic, kept free of QML so Node can test it (test/unit.d/shell).

// Which MPRIS player the island follows: one playing (the one already followed if several), else
// the last one that played, else the first with a track. playerctld only mirrors other players.
// players: [{ dbusName, isPlaying, title }]
function pickPlayer(players, lastPlayed) {
  const real = (players || []).filter(player => !/playerctld/.test(player.dbusName || "") && player.title)
  const playing = real.filter(player => player.isPlaying)
  return playing.find(player => player.dbusName === lastPlayed)
    ?? playing[0]
    ?? real.find(player => player.dbusName === lastPlayed)
    ?? real[0]
    ?? null
}

// Album art the shell may show: local files and inline data. An https address is fetched into a
// local file first, by `fuze media artwork` (webArtwork, ADR 0046): the shell itself never reaches
// the network. A browser reuses one file for every track: the track's key ends the file's address,
// so the picture is read again.
function artworkSource(url, key) {
  if (/^data:/.test(url || "")) return url
  if (!/^file:/.test(url || "")) return ""
  return key ? `${url.split("#")[0]}#${encodeURIComponent(key)}` : url
}

function webArtwork(url) {
  return /^https:\/\//.test(url || "")
}

// A time in the track, "1:05" or "1:02:05", from seconds.
function clock(seconds) {
  const total = Math.max(0, Math.floor(seconds || 0))
  const pad = number => String(number).padStart(2, "0")
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor(total / 60) % 60
  return hours ? `${hours}:${pad(minutes)}:${pad(total % 60)}` : `${minutes}:${pad(total % 60)}`
}

// Share of the track played, 0 to 1; 0 when the length is unknown.
function progress(position, length) {
  return length > 0 ? Math.max(0, Math.min(1, position / length)) : 0
}

if (typeof module !== "undefined") module.exports = { pickPlayer, artworkSource, webArtwork, clock, progress }

// The lock screen's ban (ADR 0073), read from pam_faillock itself so it shows exactly when PAM
// refuses: its rules in faillock.conf, the user's failures from `faillock --user`. An account is
// banned once `deny` valid failures fall within `fail_interval` of the last one, for `unlock_time`
// after it. Kept free of QML for Node tests.
function rules(conf) {
  const value = (name, fallback) => Number(conf.match(new RegExp(`^\\s*${name}\\s*=\\s*(\\d+)`, "m"))?.[1] ?? fallback)
  return { deny: value("deny", 3), unlockTime: value("unlock_time", 600), failInterval: value("fail_interval", 900) }
}

// Seconds the ban still lasts at `now` (seconds since the epoch), 0 when there is none.
function left(tally, conf, now) {
  const { deny, unlockTime, failInterval } = rules(conf)
  const failures = [...tally.matchAll(/^(\d{4}-\d\d-\d\d) (\d\d:\d\d:\d\d) .* V$/gm)]
    .map(([, day, time]) => new Date(`${day}T${time}`).getTime() / 1000)
  const last = Math.max(...failures)
  if (failures.filter(time => last - time < failInterval).length < deny)
    return 0
  return Math.max(0, last + unlockTime - now)
}

// What is left of it, as a clock shows a short wait: "1:58".
function countdown(seconds) {
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`
}

if (typeof module !== "undefined") module.exports = { rules, left, countdown }

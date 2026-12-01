// Substitution never scans inserted values: a user's braces remain data.
function translate(catalog, text, args) {
  const translated = Object.prototype.hasOwnProperty.call(catalog, text) ? catalog[text] : text
  return translated.replace(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g, (match, name) =>
    args && Object.prototype.hasOwnProperty.call(args, name) ? String(args[name]) : match)
}

function evaluate(rule, count, depth) {
  if (depth > 16) throw new Error("Plural rule is too deep")
  if (rule === "n") return count
  if (Number.isSafeInteger(rule) && rule >= 0) return rule
  if (!Array.isArray(rule) || rule.length !== 3) throw new Error("Invalid plural rule")
  const left = evaluate(rule[1], count, depth + 1)
  const right = evaluate(rule[2], count, depth + 1)
  switch (rule[0]) {
    case "eq": return Number(left === right)
    case "ne": return Number(left !== right)
    case "lt": return Number(left < right)
    case "le": return Number(left <= right)
    case "and": return Number(left !== 0 && right !== 0)
    case "or": return Number(left !== 0 || right !== 0)
    case "mod": if (right !== 0) return left % right
  }
  throw new Error("Invalid plural operator or divisor")
}

function plural(catalog, rules, one, other, count) {
  let category = "other"
  for (const name of Object.keys(rules).sort()) {
    if (evaluate(rules[name], count, 0)) { category = name; break }
  }
  const forms = Object.prototype.hasOwnProperty.call(catalog, one) ? catalog[one] : null
  const text = forms?.[category] ?? (count === 1 ? one : other)
  return translate({}, text, { count })
}

function applicationName(names, id, fallback) {
  return Object.prototype.hasOwnProperty.call(names, id) ? names[id] : fallback
}

function localizedApps(entries, names) {
  return entries.map(entry => ({
    id: entry.id, name: applicationName(names, entry.id, entry.name), icon: entry.icon,
    genericName: entry.genericName, keywords: entry.keywords, noDisplay: entry.noDisplay,
    startupClass: entry.startupClass, execute: () => entry.execute(),
  }))
}

if (typeof module !== "undefined") module.exports = { translate, plural, localizedApps, applicationName }

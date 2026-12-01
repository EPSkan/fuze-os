const fs = require("node:fs")
const path = require("node:path")

function parameters(text) {
  return [...new Set([...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_-]*)\}/g)].map(match => match[1]))].sort()
}

function parseCatalog(text) {
  const catalog = JSON.parse(text)
  const objects = []
  for (const match of text.matchAll(/"(?:[^"\\]|\\.)*"|[{}\[\]]/g)) {
    if (match[0] === "{") objects.push(new Set())
    else if (match[0] === "[") objects.push(null)
    else if (match[0] === "}" || match[0] === "]") objects.pop()
    else if (text.slice(match.index + match[0].length).trimStart().startsWith(":")) {
      const key = JSON.parse(match[0])
      const keys = objects.at(-1)
      if (keys.has(key)) throw new Error(`duplicate key: ${key}`)
      keys.add(key)
    }
  }
  return catalog
}

function validate(catalog, used, plurals = new Map()) {
  const errors = []
  for (const text of used) {
    if (!Object.hasOwn(catalog, text)) errors.push(`missing: ${text}`)
  }
  for (const [text, translation] of Object.entries(catalog)) {
    if (text === "$meta") continue
    if (!used.has(text)) errors.push(`unused: ${text}`)
    const plural = plurals.has(text)
    const forms = plural ? Object.keys(catalog.$meta?.plural ?? {}).concat("other").sort() : []
    if (plural && (typeof translation !== "object" || !translation || JSON.stringify(Object.keys(translation).sort()) !== JSON.stringify(forms))) {
      errors.push(`invalid plural forms: ${text}`)
      continue
    }
    for (const value of plural ? Object.values(translation) : [translation]) {
      if (typeof value !== "string" || !value.trim()) errors.push(`invalid value: ${text}`)
      else if (JSON.stringify(parameters(text)) !== JSON.stringify(parameters(value))) errors.push(`parameters differ: ${text}`)
    }
  }
  return errors
}

// Ignore comments without discarding strings containing URLs or comment delimiters.
function source(text) {
  return text.split("#[cfg(test)]")[0].replace(/"(?:[^"\\]|\\.)*"|\/\*[\s\S]*?\*\/|\/\/[^\n]*/g, match => match.startsWith('"') ? match : " ")
}

function extract(text, shell = false, includePlurals = true) {
  const used = []
  const code = shell ? text.replace(/^\s*#.*$/gm, "") : source(text)
  const literal = String.raw`"(?:[^"\\]|\\.)*"`
  const calls = new RegExp(`\\b(?:tr|trf!?|tr_args${includePlurals ? "|trn" : ""})\\s*\\(\\s*(${literal})(?:\\s*,\\s*(${literal}))?`, "g")
  for (const match of code.matchAll(calls)) {
    used.push(JSON.parse(match[1]))
  }
  if (shell) {
    for (const match of code.matchAll(new RegExp(`\\b(?:tr|fuze_tr)\\s+(${literal})`, "g"))) used.push(JSON.parse(match[1]))
  }
  return used
}

function pluralSources(text) {
  return [...source(text).matchAll(/\btrn\s*\(\s*("(?:[^"\\]|\\.)*")\s*,\s*("(?:[^"\\]|\\.)*")/g)]
    .map(match => [JSON.parse(match[1]), JSON.parse(match[2])])
}

function unwrapped(text, shell = false) {
  const code = shell ? text.replace(/^\s*#.*$/gm, "") : source(text)
  const errors = []
  const sinks = shell ? /\b(?:echo|printf)\s+"([^"\n]*)"/g
    : /\b(?:Err|ok_or|wrong_type|Unsupported|Rejected|Canceled)\s*\(\s*(?:format!\s*\(\s*)?"([^"\n]+)"|\.(?:set_)?(?:title|subtitle|label|placeholder_text|tooltip_text|description|heading|body)\s*\(\s*"([^"\n]+)"|\b(?:text|placeholderText|label|tooltipText|Accessible\.name)\s*:\s*"([^"\n]+)"/g
  for (const match of code.matchAll(sinks)) {
    const text = match.slice(1).find(Boolean)
    if (text && /[A-Za-z]{2}/.test(text) && !text.startsWith("$") && !/^(LANG=|[a-z]{2}_[A-Z]{2}\.UTF-8 UTF-8$)/.test(text)) errors.push(text)
  }
  if (!shell) {
    for (const match of code.matchAll(/\b(?:e?println!)\s*\(\s*"([^"\n]+)"/g)) {
      const literal = match[1].replace(/\{[^}]*\}/g, "").trim()
      if (/[A-Za-z]{2}/.test(literal) && literal !== "fuze:") errors.push(match[1])
    }
  }
  return errors
}

function argumentLists(code, pattern) {
  return [...code.matchAll(pattern)].map(match => {
    const open = match.index + match[0].length - 1
    let start = open + 1, depth = 0, quoted = false
    const args = []
    for (let index = start; index < code.length; index++) {
      const char = code[index]
      if (quoted) {
        if (char === "\\") index++
        else if (char === '"') quoted = false
      } else if (char === '"') quoted = true
      else if ("({[".includes(char)) depth++
      else if (")}]".includes(char)) {
        if (depth-- === 0) { args.push(code.slice(start, index).trim()); break }
      } else if (char === "," && depth === 0) { args.push(code.slice(start, index).trim()); start = index + 1 }
    }
    return args.filter(Boolean)
  })
}

function callParameters(text, qml = false) {
  const errors = []
  const code = source(text)
  for (const args of argumentLists(code, qml ? /\bI18n\.tr\s*\(/g : /\btrf!\s*\(/g)) {
    if (!/^"(?:[^"\\]|\\.)*"$/.test(args[0])) continue
    const text = JSON.parse(args[0])
    const supplied = qml ? argumentLists(`params(${(args[1] || "{}").slice(1, -1)})`, /params\(/g)[0].map(arg => arg.match(/^([A-Za-z_][A-Za-z0-9_]*)\s*:/)?.[1])
      : args.slice(1).map(arg => arg.match(/^([A-Za-z_][A-Za-z0-9_]*)/)?.[1])
    if (JSON.stringify(parameters(text)) !== JSON.stringify([...new Set(supplied)].sort())) errors.push(text)
  }
  for (const [one, other] of pluralSources(code)) {
    if (JSON.stringify(parameters(one)) !== '["count"]' || JSON.stringify(parameters(other)) !== '["count"]') errors.push(one)
  }
  return errors
}

function files(root) {
  return fs.readdirSync(root, { withFileTypes: true }).flatMap(entry => {
    const file = path.join(root, entry.name)
    return entry.isDirectory() ? files(file) : [file]
  })
}

if (require.main === module) {
  const root = process.argv[2]
  const used = new Set([
    ...JSON.parse(fs.readFileSync(process.argv[3], "utf8")),
    ...fs.readFileSync(process.argv[4], "utf8").split("\n").filter(Boolean),
  ])
  let errors = []
  const singulars = new Set(used)
  const plurals = new Map()
  for (const directory of ["cli/src", "settings/src", "shell", "install", "bin", "rootfs/usr/lib/fuze"]) {
    for (const file of files(path.join(root, directory))) {
      if (!/\.(rs|qml|js|sh)$/.test(file) && !file.includes("/bin/") && !file.includes("/usr/lib/fuze/") && !file.endsWith("/install/run")) continue
      if (/(_tests|\.test)\./.test(file) || /\/(i18n|plurals)\.rs$/.test(file)) continue
      const text = fs.readFileSync(file, "utf8")
      const shell = file.includes("/install/") || file.includes("/bin/") || file.includes("/usr/lib/fuze/")
      extract(text, shell).forEach(text => used.add(text))
      extract(text, shell, false).forEach(text => singulars.add(text))
      pluralSources(text).forEach(([one, other]) => plurals.set(one, other))
      if (!shell) errors.push(...callParameters(text, file.endsWith(".qml")).map(text => `${path.relative(root, file)}: call parameters differ: ${text}`))
      errors.push(...unwrapped(text, shell).map(text => `${path.relative(root, file)}: untranslated: ${text}`))
    }
  }
  const repository = fs.readFileSync(path.join(root, "rootfs/usr/share/fuze/configure-repository"), "utf8")
  extract(repository, true).forEach(text => used.add(text))
  for (const text of plurals.keys()) {
    if (singulars.has(text)) errors.push(`plural source used without trn: ${text}`)
  }
  const directory = path.join(root, "rootfs/usr/share/fuze/i18n")
  for (const file of fs.readdirSync(directory).filter(file => file.endsWith(".json"))) {
    const catalog = parseCatalog(fs.readFileSync(path.join(directory, file), "utf8"))
    errors.push(...validate(catalog, used, plurals).map(error => `${file}: ${error}`))
  }
  if (process.env.FUZE_I18N_SOURCES) fs.writeFileSync(process.env.FUZE_I18N_SOURCES, JSON.stringify([...used].sort(), null, 2))
  if (errors.length) { console.error(errors.join("\n")); process.exitCode = 1 }
  else console.log(`catalogs cover ${used.size} displayed sources, no unused keys or invalid parameters`)
}

module.exports = { callParameters, parseCatalog, extract, pluralSources, unwrapped, validate }

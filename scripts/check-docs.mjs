#!/usr/bin/env node
// Valide le JSON des traductions et les liens relatifs de la documentation.
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { dirname, resolve, relative, extname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
let errors = 0

function fail(message) {
  errors += 1
  console.error(`✗ ${message}`)
}

// 1. Fichiers de traduction
const translationsDir = join(root, 'translations')
const translations = {}
for (const name of readdirSync(translationsDir).filter((f) => f.endsWith('.json'))) {
  const path = join(translationsDir, name)
  try {
    translations[name] = JSON.parse(readFileSync(path, 'utf8'))
    console.log(`✓ JSON translations/${name}`)
  } catch (error) {
    fail(`JSON invalide dans translations/${name} : ${error.message}`)
  }
}

// 2. Parité des clés par rapport au français
function flattenKeys(value, prefix = '') {
  return Object.entries(value).flatMap(([key, child]) =>
    child && typeof child === 'object'
      ? flattenKeys(child, `${prefix}${key}.`)
      : [`${prefix}${key}`],
  )
}

if (translations['fr.json']) {
  const reference = new Set(flattenKeys(translations['fr.json']))
  const blockingLocales = new Set(['en.json'])
  for (const [name, content] of Object.entries(translations)) {
    if (name === 'fr.json') continue
    const keys = new Set(flattenKeys(content))
    const missing = [...reference].filter((key) => !keys.has(key))
    const extra = [...keys].filter((key) => !reference.has(key))
    if (missing.length === 0 && extra.length === 0) {
      console.log(`✓ clés translations/${name} complètes (${keys.size})`)
      continue
    }
    const details = [
      missing.length > 0 ? `${missing.length} manquante(s)` : null,
      extra.length > 0 ? `${extra.length} en trop` : null,
    ].filter(Boolean).join(', ')
    const sample = [...missing, ...extra].slice(0, 5).join(', ')
    if (blockingLocales.has(name)) {
      fail(`parité translations/${name} : ${details} (ex. ${sample})`)
    } else {
      console.warn(`⚠ parité translations/${name} : ${details} — traduction à compléter`)
    }
  }
} else {
  fail('translations/fr.json est introuvable')
}

// 3. Liens relatifs de la documentation
const docFiles = [join(root, 'README.md'), join(root, 'ARCHITECTURE.md'), join(root, 'CONTRIBUTING.md'), join(root, 'CODE_OF_CONDUCT.md'), join(root, 'SECURITY.md')]
const docsDir = join(root, 'docs')
function walk(dir) {
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry)
    if (statSync(full).isDirectory()) {
      if (entry === 'node_modules') continue
      walk(full)
    } else if (extname(full) === '.md') {
      docFiles.push(full)
    }
  }
}
walk(docsDir)

const linkPattern = /!?\[[^\]]*\]\(([^)]+)\)/g
let checkedLinks = 0
for (const file of docFiles) {
  const content = readFileSync(file, 'utf8')
  let match
  while ((match = linkPattern.exec(content)) !== null) {
    let target = match[1].trim().split(/\s+/)[0]
    if (!target || target.startsWith('#') || /^[a-z][a-z0-9+.-]*:/i.test(target) || target.startsWith('/')) continue
    target = target.split('#')[0].split('?')[0]
    if (!target) continue
    let decoded = target
    try {
      decoded = decodeURIComponent(target)
    } catch {
      // garde la cible brute si le décodage échoue
    }
    checkedLinks += 1
    const resolved = resolve(dirname(file), decoded)
    try {
      statSync(resolved)
    } catch {
      fail(`lien cassé dans ${relative(root, file)} -> ${target}`)
    }
  }
}

console.log(`✓ ${checkedLinks} liens relatifs vérifiés dans ${docFiles.length} fichiers`)

if (errors > 0) {
  console.error(`\n${errors} problème(s) détecté(s).`)
  process.exit(1)
}
console.log('\nDocumentation et traductions valides.')

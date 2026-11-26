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
for (const name of readdirSync(translationsDir).filter((f) => f.endsWith('.json'))) {
  const path = join(translationsDir, name)
  try {
    JSON.parse(readFileSync(path, 'utf8'))
    console.log(`✓ JSON translations/${name}`)
  } catch (error) {
    fail(`JSON invalide dans translations/${name} : ${error.message}`)
  }
}

// 2. Liens relatifs de la documentation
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

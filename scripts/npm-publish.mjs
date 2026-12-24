import { execFileSync, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'

const registry = 'https://registry.npmjs.org/'
const [version] = process.argv.slice(2)
if (!version) throw new Error('usage: node scripts/npm-publish.mjs <version>')

const launcherName = JSON.parse(readFileSync(new URL('../npm/stratum-lint/package.json', import.meta.url))).name
const packages = readFileSync('npm-out.txt', 'utf8').trim().split(/\r?\n/).map(entry => {
  const filename = path.basename(entry)
  const tarball = `./npm-out/${filename}`
  const manifest = JSON.parse(execFileSync('tar', ['-xOf', tarball, 'package/package.json'], { encoding: 'utf8' }))
  const { name, version: actualVersion } = manifest
  if (typeof name !== 'string' || actualVersion !== version || filename !== `${name.replace(/^@/, '').replace('/', '-')}-${version}.tgz`) {
    throw new Error(`${tarball}: invalid package name or version`)
  }
  return { tarball, manifest, integrity: `sha512-${createHash('sha512').update(readFileSync(tarball)).digest('base64')}` }
})

const launcher = packages.at(-1)?.manifest
const dependencies = Object.entries(launcher?.optionalDependencies ?? {})
const platforms = packages.slice(0, -1).map(({ manifest }) => manifest.name)
if (launcher?.name !== launcherName || !platforms.length || new Set(platforms).size !== platforms.length ||
    dependencies.length !== platforms.length || dependencies.some(([name, v]) => !platforms.includes(name) || v !== version) ||
    platforms.some(name => !name.startsWith(`${launcherName}-`))) {
  throw new Error('Expected platform packages exactly matching the launcher dependencies, followed by the launcher')
}

for (const pkg of packages) {
  if (await alreadyPublished(pkg)) {
    console.log(`Already published: ${pkg.manifest.name}@${version}`)
    continue
  }
  const result = spawnSync('npm', ['publish', pkg.tarball, '--access', 'public', '--provenance', '--registry', registry], { stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) {
    throw new Error(`npm publish ${pkg.manifest.name}@${version} failed (${result.status ?? result.signal})`)
  }
  let confirmed = await alreadyPublished(pkg)
  for (const wait of [1000, 2000, 4000]) {
    if (confirmed) break
    await delay(wait)
    confirmed = await alreadyPublished(pkg)
  }
  if (!confirmed) throw new Error(`npm registry has not confirmed ${pkg.manifest.name}@${version}`)
}

async function alreadyPublished({ manifest, integrity }) {
  const { name } = manifest
  const url = `${registry}${encodeURIComponent(name)}/${encodeURIComponent(version)}`
  const response = await fetch(url, { signal: AbortSignal.timeout(30_000), redirect: 'error', headers: { 'cache-control': 'no-cache' } })
  if (response.status === 404) return false
  if (response.status !== 200) throw new Error(`${name}@${version}: registry HTTP ${response.status}`)
  const published = await response.json()
  if (published.name !== name || published.version !== version || published.dist?.integrity !== integrity) {
    throw new Error(`${name}@${version}: published metadata or tarball integrity differs`)
  }
  return true
}

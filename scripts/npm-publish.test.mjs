import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import http from 'node:http'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { test } from 'node:test'

const version = '0.10.0'
const launcher = '@petukhovart/stratum-lint'
const platform = `${launcher}-linux-x64`
const fixtureCode = `
import cp, { execFileSync } from 'node:child_process'
import { syncBuiltinESMExports } from 'node:module'
import fs from 'node:fs'
import { createHash } from 'node:crypto'
const lookup = globalThis.fetch
const address = process.env.TEST_REGISTRY
const state = process.env.TEST_NPM_STATE
const calls = process.env.TEST_NPM_CALLS
const mode = process.env.TEST_NPM_MODE
const registry = 'https://registry.npmjs.org/'
globalThis.fetch = (url, opts) => {
  if (!url.startsWith(registry)) throw new Error('Unexpected registry: ' + url)
  return lookup(address + '/' + url.slice(registry.length), opts)
}
const spawn = cp.spawnSync
cp.spawnSync = (command, args, options) => {
  if (command !== 'npm') return spawn(command, args, options)
  if (args[0] !== 'publish' || args.at(-1) !== registry) throw new Error('Unexpected npm arguments')
  const manifest = JSON.parse(execFileSync('tar', ['-xOf', args[1], 'package/package.json'], { encoding: 'utf8' }))
  fs.appendFileSync(calls, manifest.name + '\\n')
  const published = JSON.parse(fs.readFileSync(state))
  if (published[manifest.name] || mode === 'no-auth') {
    console.error(mode === 'no-auth' ? 'npm error code ENEEDAUTH' : 'npm error code EPUBLISHCONFLICT')
    return { status: 1 }
  }
  if (mode !== 'missing-after-publish') {
    published[manifest.name] = { name: manifest.name, version: manifest.version, dist: {
      integrity: 'sha512-' + createHash('sha512').update(fs.readFileSync(args[1])).digest('base64')
    } }
    fs.writeFileSync(state, JSON.stringify(published))
  }
  return { status: 0 }
}
syncBuiltinESMExports()
`

async function runCase(mode, previous, reverse = false) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'stratum-publish-'))
  const state = path.join(dir, 'registry.json')
  const calls = path.join(dir, 'calls.txt')
  const mock = path.join(dir, 'mock.mjs')
  const tarballs = []
  const registry = {}
  const payloads = [{ name: platform, version }, { name: launcher, version, optionalDependencies: { [platform]: version } }]
  fs.mkdirSync(path.join(dir, 'npm-out'))
  fs.mkdirSync(path.join(dir, 'package'))
  for (const manifest of payloads) {
    fs.writeFileSync(path.join(dir, 'package/package.json'), JSON.stringify(manifest))
    const tarball = `npm-out/${manifest.name.slice(1).replace('/', '-')}-${version}.tgz`
    execFileSync('tar', ['-czf', tarball, 'package'], { cwd: dir })
    tarballs.push(tarball)
    if (previous.includes(manifest.name)) {
      const integrity = createHash('sha512').update(fs.readFileSync(path.join(dir, tarball))).digest('base64')
      registry[manifest.name] = { name: manifest.name, version, dist: { integrity: `sha512-${integrity}` } }
    }
  }
  if (mode === 'mismatch') registry[platform].dist.integrity = 'sha512-wrong'
  if (mode === 'wrong-name') registry[platform].name = launcher
  fs.writeFileSync(state, JSON.stringify(registry))
  fs.writeFileSync(calls, '')
  fs.writeFileSync(mock, fixtureCode)
  fs.writeFileSync(path.join(dir, 'npm-out.txt'), (reverse ? tarballs.reverse() : tarballs).join('\n') + '\n')
  const delayed = new Set()
  const server = http.createServer((request, response) => {
    if (mode === 'disconnect') {
      request.socket.destroy()
      return
    }
    const [, name, requestedVersion] = request.url.split('/')
    const record = JSON.parse(fs.readFileSync(state))[decodeURIComponent(name)]
    const pending = mode === 'delayed' && record && !delayed.has(name)
    if (pending) delayed.add(name)
    const status = mode === 'unavailable' ? 503 : !pending && record?.version === requestedVersion ? 200 : 404
    response.writeHead(status, { 'content-type': 'application/json' })
    response.end(JSON.stringify(record ?? {}))
  })
  try {
    await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
    let output = ''
    const env = { ...process.env, TEST_REGISTRY: `http://127.0.0.1:${server.address().port}`, TEST_NPM_STATE: state, TEST_NPM_CALLS: calls, TEST_NPM_MODE: mode }
    const child = spawn(process.execPath, ['--import', pathToFileURL(mock).href, fileURLToPath(new URL('./npm-publish.mjs', import.meta.url)), version], { cwd: dir, env })
    child.stdout.on('data', data => { output += data })
    child.stderr.on('data', data => { output += data })
    const status = await new Promise((resolve, reject) => { child.on('close', resolve); child.on('error', reject) })
    return { status, output, published: fs.readFileSync(calls, 'utf8').trim().split('\n').filter(Boolean) }
  } finally {
    server.close()
    fs.rmSync(dir, { recursive: true, force: true })
  }
}

test('resume only identical packages and publish launcher last', async () => {
  const result = await runCase('normal', [platform])
  assert.equal(result.status, 0, result.output)
  assert.deepEqual(result.published, [launcher])
  assert.match(result.output, /Already published:/)
})

test('verify new platform before launcher and skip a fully published set', async () => {
  let result = await runCase('normal', [])
  assert.equal(result.status, 0, result.output)
  assert.deepEqual(result.published, [platform, launcher])
  result = await runCase('normal', [platform, launcher])
  assert.equal(result.status, 0, result.output)
  assert.deepEqual(result.published, [])
})

test('reject mismatched published bytes, registry error, and wrong package order before publishing', async () => {
  for (const [mode, previous, reverse, expected] of [['mismatch', [platform], false, /integrity differs/], ['wrong-name', [platform], false, /integrity differs/], ['unavailable', [], false, /registry HTTP 503/], ['disconnect', [], false, /fetch failed/], ['normal', [], true, /Expected platform packages/]]) {
    const result = await runCase(mode, previous, reverse)
    assert.notEqual(result.status, 0, result.output)
    assert.deepEqual(result.published, [])
    assert.match(result.output, expected)
  }
})

test('stop on npm auth failure or unconfirmed publication without releasing the launcher', async () => {
  for (const [mode, expected] of [['no-auth', /ENEEDAUTH/], ['missing-after-publish', /has not confirmed/]]) {
    const result = await runCase(mode, [])
    assert.notEqual(result.status, 0, result.output)
    assert.deepEqual(result.published, [platform])
    assert.match(result.output, expected)
  }
})

test('retry only registry readback when newly published metadata is not yet visible', async () => {
  const result = await runCase('delayed', [])
  assert.equal(result.status, 0, result.output)
  assert.deepEqual(result.published, [platform, launcher])
})

import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'

const script = fileURLToPath(new URL('./compare-benches.mjs', import.meta.url))

function compare(t, samples) {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), 'criterion-compare-'))
  t.after(() => fs.rmSync(cwd, { recursive: true, force: true }))
  const root = path.join(cwd, 'target', 'criterion')
  for (const [name, baseline, mean] of samples) {
    const dir = path.join(root, name, baseline)
    fs.mkdirSync(dir, { recursive: true })
    fs.writeFileSync(path.join(dir, 'estimates.json'), JSON.stringify({ mean: { point_estimate: mean } }))
  }
  const result = spawnSync(process.execPath, [script, 'main', 'pr'], {
    cwd,
    env: { ...process.env, CRITERION_HOME: root, BENCH_THRESHOLD_PCT: '10' },
    encoding: 'utf8',
  })
  assert.ifError(result.error)
  return result
}

test('missing measurements cannot pass the benchmark gate', (t) => {
  const { status, stdout, stderr } = compare(t, [])
  assert.equal(status, 1, stdout + stderr)
  assert.match(stderr, /Missing Criterion results/)
})

test('unmatched measurements cannot pass the benchmark gate', (t) => {
  const { status, stdout, stderr } = compare(t, [['first', 'main', 100], ['second', 'pr', 100]])
  assert.equal(status, 1, stdout + stderr)
  assert.match(stderr, /No matching Criterion measurements/)
})

test('a measured 12% regression fails the benchmark gate', (t) => {
  const { status, stdout } = compare(t, [['bench', 'main', 100], ['bench', 'pr', 112]])
  assert.equal(status, 1)
  assert.match(stdout, /regressed by 12\.00%/)
})

test('matched measurements within budget pass; distinct groups are compared separately', (t) => {
  const first = path.join('first', 'same')
  const second = path.join('second', 'same')
  const { status, stdout, stderr } = compare(t, [
    [first, 'main', 100], [first, 'pr', 105],
    [second, 'main', 50], [second, 'pr', 49],
  ])
  assert.equal(status, 0, stdout + stderr)
  assert.ok(stdout.includes(first))
  assert.ok(stdout.includes(second))
  assert.match(stdout, /no regressions in 2 benchmark\(s\)/)
})

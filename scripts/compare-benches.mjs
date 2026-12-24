#!/usr/bin/env node
import fs from 'node:fs'
import path from 'node:path'

const [base = 'main', next = 'pr'] = process.argv.slice(2)
const threshold = Number(process.env.BENCH_THRESHOLD_PCT ?? 10)
const baselineDir = process.env.CRITERION_HOME ?? path.join('target', 'criterion')

if (!Number.isFinite(threshold) || threshold < 0) throw new Error('Invalid BENCH_THRESHOLD_PCT')
if (!fs.existsSync(baselineDir)) throw new Error(`Missing Criterion results: ${baselineDir}`)

const readMean = (file) => {
  const mean = JSON.parse(fs.readFileSync(file, 'utf8')).mean?.point_estimate
  if (!Number.isFinite(mean) || mean <= 0) throw new Error(`Invalid mean estimate in ${file}`)
  return mean
}

const estimates = (label) => new Map(findEstimates(baselineDir, label).map((file) => [
  path.relative(baselineDir, path.dirname(path.dirname(file))), file,
]))
const before = estimates(base)
const after = estimates(next)
let compared = 0
let regressions = 0
for (const name of new Set([...before.keys(), ...after.keys()])) {
  if (!before.has(name) || !after.has(name)) {
    console.log(`skip: ${name} (no ${before.has(name) ? next : base} baseline)`)
    continue
  }
  const b = readMean(before.get(name))
  const n = readMean(after.get(name))
  const delta = ((n - b) / b) * 100
  const sign = delta >= 0 ? '+' : ''
  compared++
  console.log(`${name.padEnd(60)} base=${b.toFixed(2)}ns new=${n.toFixed(2)}ns delta=${sign}${delta.toFixed(2)}%`)
  if (delta > threshold) {
    console.log(`::error::${name} regressed by ${delta.toFixed(2)}% (threshold ${threshold}%)`)
    regressions++
  }
}

if (compared === 0) throw new Error(`No matching Criterion measurements for ${base} and ${next}`)
if (regressions > 0) {
  console.log(`${regressions} bench(es) regressed beyond ${threshold}%`)
  process.exit(1)
}
console.log(`no regressions in ${compared} benchmark(s)`)

function findEstimates(dir, baseline) {
  const found = []
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const entryPath = path.join(dir, entry.name)
    if (!entry.isDirectory()) continue
    const estimates = path.join(entryPath, 'estimates.json')
    if (entry.name === baseline && fs.existsSync(estimates)) found.push(estimates)
    else found.push(...findEstimates(entryPath, baseline))
  }
  return found
}

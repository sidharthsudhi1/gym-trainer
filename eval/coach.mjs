// Runs the coach scenarios against a deployed coach Worker and the real model.
//
//   NEXT_SET_CODE=... COACH_URL=https://<your-worker>.workers.dev/coach node eval/coach.mjs
//
// Options: --only <name>[,<name>...]  --repeat <n>  (the model varies, so
// repeat to see how often a scenario passes; the summary counts a scenario as
// passing only when every run passed). --rejudge <results file> checks
// saved replies again after the checks change, without calling the model. The scenarios and the checks
// live in engine/examples/coach_eval.rs; this script only sends and collects.
// Results are written to eval/results/<time>.json.

import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const CODE = process.env.NEXT_SET_CODE;
const URL = process.env.COACH_URL;
// Must be one of the Worker's ALLOWED_ORIGINS; the local test address is.
const ORIGIN = process.env.COACH_ORIGIN ?? 'http://localhost:8080';
// Stays under the Worker's limit of model requests a minute from one address
// (10 before /agent was added, 60 after).
const PAUSE_MS = Number(process.env.COACH_PAUSE_MS ?? 7000);

const rejudge = process.argv.includes('--rejudge');
if (!rejudge && (!CODE || !URL)) {
  console.error('Set NEXT_SET_CODE (your access code) and COACH_URL (your Worker address ending in /coach).');
  process.exit(2);
}

const arg = (name) => {
  const i = process.argv.indexOf(name);
  return i < 0 ? undefined : process.argv[i + 1];
};
const repeat = Number(arg('--repeat') ?? 1);

execFileSync('cargo', ['build', '-q', '-p', 'engine', '--example', 'coach_eval'], { cwd: ROOT, stdio: 'inherit' });
const bin = join(ROOT, 'target', 'debug', 'examples', 'coach_eval');
const run = (args, input) => execFileSync(bin, args, { cwd: ROOT, input, encoding: 'utf8' });

const all = run(['list']).trim().split('\n');
const only = arg('--only')?.split(',');
const names = only ? all.filter((n) => only.includes(n)) : all;
if (only && names.length !== only.length) {
  console.error(`Unknown scenario. Known: ${all.join(', ')}`);
  process.exit(2);
}

/** Sends one request and returns the whole streamed reply. */
async function ask(body) {
  const res = await fetch(URL, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', 'X-Coach-Code': CODE, Origin: ORIGIN },
    body,
  });
  if (!res.ok) throw new Error(`coach answered ${res.status}: ${await res.text()}`);
  const text = await res.text();
  let reply = '';
  for (const line of text.split('\n')) {
    const data = line.startsWith('data:') ? line.slice(5).trim() : '';
    if (!data || data === '[DONE]') continue;
    try {
      reply += JSON.parse(data).choices?.[0]?.delta?.content ?? '';
    } catch {
      // A partial or non-JSON line: skip it.
    }
  }
  return reply;
}

if (rejudge) {
  const { readFileSync } = await import('node:fs');
  const saved = JSON.parse(readFileSync(arg('--rejudge'), 'utf8'));
  const judged = [];
  for (const old of saved.filter((r) => r.raw !== undefined)) {
    const r = JSON.parse(run(['judge', old.scenario], old.raw));
    judged.push(r);
    console.log(`${r.pass ? 'PASS' : 'FAIL'}  ${r.scenario}`);
    for (const c of r.checks.filter((c) => !c.ok)) console.log(`        - ${c.name} (${c.detail})`);
  }
  console.log(`\n${run(['summary'], JSON.stringify(judged)).trimEnd()}`);
  process.exit(0);
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const results = [];
let first = true;
for (const name of names) {
  for (let i = 0; i < repeat; i++) {
    if (!first) await sleep(PAUSE_MS);
    first = false;
    let result;
    try {
      const raw = await ask(run(['request', name]));
      result = { ...JSON.parse(run(['judge', name], raw)), raw };
    } catch (e) {
      result = { scenario: name, pass: false, error: e.message, checks: [] };
    }
    results.push(result);
    const failed = result.checks.filter((c) => !c.ok).map((c) => `${c.name} (${c.detail})`);
    console.log(`${result.pass ? 'PASS' : 'FAIL'}  ${name}${repeat > 1 ? ` #${i + 1}` : ''}${result.error ? `  error: ${result.error}` : ''}`);
    for (const f of failed) console.log(`        - ${f}`);
  }
}

const dir = join(ROOT, 'eval', 'results');
mkdirSync(dir, { recursive: true });
const file = join(dir, `${new Date().toISOString().replaceAll(':', '-')}.json`);
writeFileSync(file, JSON.stringify(results, null, 2));
console.log(`\n${run(['summary'], JSON.stringify(results)).trimEnd()}`);
console.log(`Replies and checks: ${file}`);
process.exitCode = results.every((r) => r.pass) ? 0 : 1;

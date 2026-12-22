#!/usr/bin/env node
// Scores a model, or a prompt, against the Persian cases. See README.md.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { load, pick } from './lib/cases.mjs';
import { fake, samples } from './lib/fake.mjs';
import { report, runAll } from './lib/run.mjs';

const here = dirname(fileURLToPath(import.meta.url));

const USAGE = `usage: node evals/run.mjs [options]

  --api-base <url>     the provider's OpenAI-compatible base, e.g. https://api.avalai.ir/v1
                       (or EVAL_API_BASE). There is no default.
  --model <name>       the model to judge (or EVAL_MODEL)
  --fake               no network: a local stand-in answers each case with its sample reply
  --system-file <f>    judge a prompt: this file replaces every case's system message
  --only <ids|groups>  comma-separated case ids or group names
  --cases <dir>        another folder of cases (default: evals/cases)
  --min <0..1>         exit 1 when the total is below this (default 0: never)
  --json <file>        also write the result as JSON
  --show-replies       keep each reply in the JSON file
  --timeout <seconds>  per call (default 60)
  --max-tokens <n>     per call (default: the provider's own)
  --list               print the cases and exit

The key is read from EVAL_API_KEY and is never printed.`;

function fail(message) {
  console.error(message);
  process.exit(2);
}

let a;
try {
  ({ values: a } = parseArgs({
  options: {
    'api-base': { type: 'string' },
    model: { type: 'string' },
    fake: { type: 'boolean' },
    'system-file': { type: 'string' },
    only: { type: 'string' },
    cases: { type: 'string' },
    min: { type: 'string' },
    json: { type: 'string' },
    'show-replies': { type: 'boolean' },
    timeout: { type: 'string' },
    'max-tokens': { type: 'string' },
    list: { type: 'boolean' },
    help: { type: 'boolean', short: 'h' },
  },
  }));
} catch (e) {
  fail(`${e.message}\n\n${USAGE}`);
}
if (a.help) {
  console.log(USAGE);
  process.exit(0);
}

let cases;
try {
  cases = pick(load(a.cases ?? join(here, 'cases')), a.only);
} catch (e) {
  fail(e.message);
}
if (a.list) {
  for (const c of cases) console.log(`${c.group}\t${c.id}\t${c.about}`);
  process.exit(0);
}

const min = Number(a.min ?? 0);
if (!(min >= 0 && min <= 1)) fail('--min is a number from 0 to 1');
const timeout = Number(a.timeout ?? 60);
if (!(timeout > 0)) fail('--timeout is a number of seconds above 0');
const maxTokens = a['max-tokens'] === undefined ? undefined : Number(a['max-tokens']);
if (maxTokens !== undefined && !(Number.isInteger(maxTokens) && maxTokens > 0)) fail('--max-tokens is a whole number above 0');
let system = null;
if (a['system-file']) {
  try {
    system = readFileSync(a['system-file'], 'utf8');
  } catch {
    fail(`--system-file: cannot read ${a['system-file']}`);
  }
  if (!system.trim()) fail('--system-file: the file is empty');
}

let apiBase = a['api-base'] ?? process.env.EVAL_API_BASE;
let model = a.model ?? process.env.EVAL_MODEL;
let stand = null;
if (a.fake) {
  stand = await fake(samples(cases));
  apiBase = stand.apiBase;
  model = 'fake';
} else if (!apiBase || !model) {
  fail(`--api-base and --model are needed (or --fake).\n\n${USAGE}`);
}

const run = await runAll(
  cases,
  {
    apiBase,
    apiKey: stand ? null : process.env.EVAL_API_KEY,
    model,
    system,
    timeoutMs: timeout * 1000,
    maxTokens,
    keepReplies: Boolean(a['show-replies']),
  },
);
await stand?.close();

console.log(report(run));
if (a.json) writeFileSync(a.json, JSON.stringify(run, null, 2) + '\n');
// Every call failed: there is no score to read, whatever --min says.
if (run.cases.every((r) => r.error)) {
  console.error('every call failed: check the base address, the model name and the key');
  process.exit(3);
}
process.exit(run.total < min ? 1 : 0);

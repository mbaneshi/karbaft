// Cases as data: one JSON file per group under `cases/`, each a list of cases.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { CHECKS, judge } from './checks.mjs';

const ID = /^[a-z][a-z0-9-]{2,60}$/;
const ROLES = ['system', 'user', 'assistant'];

/** What is wrong with one case, as a list of sentences; empty when it is well formed. */
export function problems(c) {
  const out = [];
  if (!ID.test(c.id ?? '')) out.push('id: lowercase letters, digits and "-", 3 to 61 characters');
  if (typeof c.about !== 'string' || !c.about.trim()) out.push('about: one line on what the case asks');
  if (!Array.isArray(c.messages) || c.messages.length === 0) out.push('messages: at least one');
  for (const m of c.messages ?? []) {
    if (!ROLES.includes(m.role) || typeof m.content !== 'string' || !m.content.trim()) {
      out.push('messages: each has a role (system, user, assistant) and text');
    }
  }
  if (c.messages?.at(-1)?.role !== 'user') out.push('messages: the last one is the user');
  if (!Array.isArray(c.expect) || c.expect.length === 0) out.push('expect: at least one check');
  for (const e of c.expect ?? []) {
    if (!CHECKS[e.check]) out.push(`expect: unknown check "${e.check}"`);
  }
  if (typeof c.sample !== 'string' || !c.sample.trim()) out.push('sample: a reply that passes every check');
  if (out.length) return out;
  // Running the checks on the sample finds a check with a missing or wrong
  // field before any model is called, and holds the sample to its own case.
  try {
    const failed = judge(c.expect, c.sample).filter((k) => !k.ok);
    if (failed.length) out.push(`sample: fails ${failed.map((k) => k.check).join(', ')}`);
  } catch (e) {
    out.push(`expect: ${e.message}`);
  }
  return out;
}

/** Every case under `dir`, sorted by file then order, with its group (the file's name). */
export function load(dir) {
  const cases = [];
  for (const file of readdirSync(dir).filter((f) => f.endsWith('.json')).sort()) {
    const group = file.replace(/\.json$/, '');
    const list = JSON.parse(readFileSync(join(dir, file), 'utf8'));
    if (!Array.isArray(list)) throw new Error(`${file}: a JSON list of cases`);
    for (const c of list) {
      const wrong = problems(c);
      if (wrong.length) throw new Error(`${file}, case ${c.id ?? '?'}: ${wrong.join('; ')}`);
      cases.push({ ...c, group });
    }
  }
  const seen = new Set();
  const asked = new Set();
  for (const c of cases) {
    if (seen.has(c.id)) throw new Error(`case id ${c.id} is used twice`);
    seen.add(c.id);
    // The stand-in provider finds a case by its messages.
    const key = JSON.stringify(c.messages);
    if (asked.has(key)) throw new Error(`case ${c.id} repeats another case's messages`);
    asked.add(key);
  }
  return cases;
}

/** The cases a run was asked for: an id, a group, or all of them. */
export function pick(cases, only) {
  if (!only) return cases;
  const wanted = only.split(',').map((s) => s.trim()).filter(Boolean);
  const unknown = wanted.filter((w) => !cases.some((c) => c.id === w || c.group === w));
  if (unknown.length || wanted.length === 0) throw new Error(`no case or group named ${unknown.join(', ') || only}`);
  return cases.filter((c) => wanted.includes(c.id) || wanted.includes(c.group));
}

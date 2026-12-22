// Runs cases against a provider and scores them.
import { judge } from './checks.mjs';
import { complete } from './provider.mjs';

/** The messages a case sends. `system`, when given, replaces the case's own
 * system message: that is how a prompt is judged against the same cases. */
export function messagesOf(c, system) {
  if (!system) return c.messages;
  return [{ role: 'system', content: system }, ...c.messages.filter((m) => m.role !== 'system')];
}

/** One case: its score is the share of its checks that hold. A case whose
 * call failed scores 0 and says why. */
export async function runCase(c, opts) {
  const got = await complete({ ...opts, messages: messagesOf(c, opts.system) });
  if (got.error) {
    return { id: c.id, group: c.group, score: 0, error: got.error, checks: [] };
  }
  const checks = judge(c.expect, got.reply);
  const passed = checks.filter((k) => k.ok).length;
  const out = { id: c.id, group: c.group, score: passed / checks.length, checks };
  if (opts.keepReplies) out.reply = got.reply;
  return out;
}

/** Every case in order, one call at a time. `total` is the mean of the case
 * scores, each case weighing the same; `groups` is the mean per group. */
export async function runAll(cases, opts, onCase = () => {}) {
  const results = [];
  for (const c of cases) {
    const r = await runCase(c, opts);
    results.push(r);
    onCase(r);
  }
  const mean = (rs) => (rs.length ? rs.reduce((s, r) => s + r.score, 0) / rs.length : 0);
  const groups = {};
  for (const g of [...new Set(results.map((r) => r.group))]) {
    groups[g] = mean(results.filter((r) => r.group === g));
  }
  return { model: opts.model, cases: results, groups, total: mean(results) };
}

/** One line per case, then the groups and the total. */
export function report(run) {
  const pct = (x) => `${Math.round(x * 100)}%`.padStart(4);
  const lines = [];
  for (const r of run.cases) {
    let why = '';
    if (r.error) why = `  call failed: ${r.error}`;
    else {
      const failed = r.checks.filter((k) => !k.ok);
      if (failed.length) why = '  ' + failed.map((k) => `${k.check} (${k.reason})`).join('; ');
    }
    const count = r.error ? '-/-' : `${r.checks.filter((k) => k.ok).length}/${r.checks.length}`;
    lines.push(`${pct(r.score)}  ${count.padEnd(5)} ${r.id}${why}`);
  }
  lines.push('');
  for (const [g, s] of Object.entries(run.groups)) lines.push(`${pct(s)}  group ${g}`);
  lines.push(`${pct(run.total)}  total, ${run.cases.length} cases, model ${run.model}`);
  return lines.join('\n');
}

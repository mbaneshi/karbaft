import { describe, expect, it } from 'vitest';
import { REGISTRY } from '../i18n';
import baseline from './portuguese-baseline.json';

// NOTE: this counts `bilingual()` calls only. It does not count the short pairs written with
// `resolve(LOCALE, ...)` (files.ts, plans.ts, switchHints.ts) or the server names in
// `server-names.json` (about 1,505, a separate twin, last). 100% here is not 'finished'.
// Every message file registers its twins when it loads. Importing them all lets this test count,
// per file, how many English texts have no Portuguese twin yet, so what is left is known, never guessed.
await Promise.all(
	Object.values({
		...import.meta.glob(['./*.ts', '!./*.test.ts', '!./index.ts'], { eager: false }),
		...import.meta.glob('../../routes/*/messages.ts', { eager: false }),
		...import.meta.glob('../wallet.ts', { eager: false })
	}).map((load) => (load as () => Promise<unknown>)().catch(() => undefined))
);

/** Files whose Portuguese is deliberately not written: our own control-room screens, no customer sees them. */
const EXEMPT = new Set(['lib/messages/fleet.ts']);

/**
 * Files whose Portuguese is known to be missing, and why, so the gap is a decision and not an oversight.
 * The baseline below still stops it from growing; an entry here must still be missing, or it is stale (a test).
 */
const KNOWN_GAPS: Record<string, string> = {
	'routes/charges/messages.ts':
		'charges is a rial-only screen set (routes/charges/menu.ts: currencies = [\'IRR\']), so a site that shows euro never lists it; translate when a Portuguese site needs it (28 Dec: no translation now)'
};

type Tree = Record<string, unknown>;
const isTree = (v: unknown): v is Tree => v !== null && typeof v === 'object' && !Array.isArray(v);

/** Paths (as key lists) of the texts of an English twin: strings, functions and lists count as one text each. */
function leaves(v: unknown, at: string[] = []): string[][] {
	if (isTree(v)) return Object.entries(v).flatMap(([k, x]) => leaves(x, [...at, k]));
	return [at];
}

function has(v: unknown, path: string[]): boolean {
	let cur: unknown = v;
	for (const k of path) {
		if (!isTree(cur) || !(k in cur)) return false;
		cur = cur[k];
	}
	return cur !== undefined;
}

const keyOf = (path: string[]) => JSON.stringify(path);

export function coverage(): Record<string, { total: number; missing: number; extra: number }> {
	const out: Record<string, { total: number; missing: number; extra: number }> = {};
	for (const { file, en, pt } of REGISTRY) {
		if (file === '?' || file.endsWith('.test.ts')) continue;
		const all = leaves(en);
		const row = (out[file] ??= { total: 0, missing: 0, extra: 0 });
		row.total += all.length;
		row.missing += all.filter((p) => !has(pt, p)).length;
		if (pt !== undefined) {
			const known = new Set(all.map(keyOf));
			row.extra += leaves(pt).filter((p) => !known.has(keyOf(p))).length;
		}
	}
	return out;
}

describe('Portuguese twins', () => {
	const rows = coverage();
	const files = Object.keys(rows).sort();

	it('found the message files', () => {
		expect(files.length).toBeGreaterThan(30);
	});

	it('prints what is left (files with texts still missing)', () => {
		const left = files.filter((f) => rows[f].missing > 0 && !EXEMPT.has(f));
		const counted = files.filter((f) => !EXEMPT.has(f));
		const total = counted.reduce((n, f) => n + rows[f].total, 0);
		const missing = counted.reduce((n, f) => n + rows[f].missing, 0);
		console.info(`Portuguese: ${total - missing} of ${total} texts have a twin (not counting the control-room screens, English is fine there); ${left.length} of ${counted.length} files still lack some. (bilingual() calls only: not the resolve(LOCALE, ...) pairs, not the server names.)`);
		for (const f of left) console.info(`  ${String(rows[f].missing).padStart(4)} of ${String(rows[f].total).padStart(4)}  ${f}`);
		const lower = files.filter((f) => rows[f].missing < ((baseline as Record<string, number>)[f] ?? Infinity));
		if (lower.length) {
			// After adding Portuguese texts, copy this line over portuguese-baseline.json so the gain cannot be lost.
			console.info('Lower the baseline: ' + JSON.stringify(Object.fromEntries(files.map((f) => [f, rows[f].missing]))));
		}
		expect(total).toBeGreaterThan(0);
	});

	it('every known gap is still a gap, with its reason', () => {
		for (const [f, why] of Object.entries(KNOWN_GAPS)) {
			expect(rows[f], `${f} is not a message file any more`).toBeDefined();
			expect(rows[f].missing, `${f} now has all its Portuguese: remove it from KNOWN_GAPS (${why})`).toBeGreaterThan(0);
			expect(why.length).toBeGreaterThan(20);
		}
	});

	it('has no Portuguese key that English lacks (a typo would never show)', () => {
		for (const f of files) expect(rows[f].extra, `${f} has Portuguese keys English lacks`).toBe(0);
	});

	it('never has more texts missing than the recorded baseline', () => {
		const base = baseline as Record<string, number>;
		for (const f of files) {
			const allowed = base[f] ?? rows[f].total;
			expect(rows[f].missing, `${f}: ${rows[f].missing} missing, baseline ${allowed}`).toBeLessThanOrEqual(allowed);
		}
	});
});

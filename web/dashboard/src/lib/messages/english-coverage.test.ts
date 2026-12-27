import { describe, expect, it } from 'vitest';
import { REGISTRY } from '../i18n';
import baseline from './english-baseline.json';

// English is the language every other falls back to, and since the loader ships Persian only to
// readers of Persian, a text English lacks would show as an empty place. So each file's English
// must be COMPLETE, or recorded here as incomplete: the build then ships that file's Persian
// words with the English chunk (scripts/vite-locale-twins.mjs reads english-baseline.json).
// Same method as portuguese-coverage.test.ts, one language down.
await Promise.all(
	Object.values({
		...import.meta.glob(['./*.ts', '!./*.test.ts', '!./index.ts'], { eager: false }),
		...import.meta.glob('../../routes/*/messages.ts', { eager: false }),
		...import.meta.glob('../wallet.ts', { eager: false }),
		...import.meta.glob('../lessons/*.ts', { eager: false })
	}).map((load) => (load as () => Promise<unknown>)().catch(() => undefined))
);

type Tree = Record<string, unknown>;
const isTree = (v: unknown): v is Tree => v !== null && typeof v === 'object' && !Array.isArray(v);

/** Paths of the texts of the Persian source: strings, functions and lists count as one text each. */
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

export function coverage(): Record<string, { total: number; missing: number }> {
	const out: Record<string, { total: number; missing: number }> = {};
	for (const { file, fa, en } of REGISTRY) {
		if (file === '?' || file.endsWith('.test.ts')) continue;
		const all = leaves(fa);
		const row = (out[file] ??= { total: 0, missing: 0 });
		row.total += all.length;
		row.missing += all.filter((p) => !has(en, p)).length;
	}
	return out;
}

describe('English twins', () => {
	const rows = coverage();
	const files = Object.keys(rows).sort();

	it('found the message files', () => {
		expect(files.length).toBeGreaterThan(30);
	});

	it('prints the files whose English is incomplete', () => {
		const left = files.filter((f) => rows[f].missing > 0);
		console.info(`English: ${left.length} of ${files.length} files lack some texts.`);
		for (const f of left) console.info(`  ${String(rows[f].missing).padStart(4)} of ${String(rows[f].total).padStart(4)}  ${f}`);
		const lower = files.filter((f) => rows[f].missing < ((baseline as Record<string, number>)[f] ?? Infinity));
		if (lower.length) console.info('Lower the baseline: ' + JSON.stringify(Object.fromEntries(files.map((f) => [f, rows[f].missing]))));
		expect(files.length).toBeGreaterThan(0);
	});

	it('never has more texts missing than the recorded baseline', () => {
		const base = baseline as Record<string, number>;
		for (const f of files) {
			const allowed = base[f] ?? rows[f].total;
			expect(rows[f].missing, `${f}: ${rows[f].missing} English texts missing, baseline ${allowed}`).toBeLessThanOrEqual(allowed);
		}
	});

	it('lists every file in the baseline (a file the baseline does not know counts as wholly missing)', () => {
		const base = baseline as Record<string, number>;
		for (const f of files) expect(f in base, `${f} is not in english-baseline.json`).toBe(true);
	});
});

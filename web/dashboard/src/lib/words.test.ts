// @vitest-environment node
// @ts-nocheck -- runs the build's own step, in Node.
/**
 * A Portuguese page's English is cut to what Portuguese lacks
 * (`scripts/words-rest.mjs`). Every text it takes out must stand in the
 * Portuguese twin as it runs, or a reader would fall to Persian.
 */
import { describe, expect, it } from 'vitest';
import { englishRest } from '../../scripts/words-rest.mjs';

const raw = import.meta.glob(['./messages/{en,pt}/*.ts', '../routes/**/{en,pt}/*.ts'], { query: '?raw', import: 'default', eager: true });
const run = import.meta.glob(['./messages/pt/*.ts', '../routes/**/pt/*.ts']);
const at = (value, path) => path.reduce((v, k) => v?.[k], value);
const plain = (v) => typeof v === 'object' && v !== null && !Array.isArray(v);

describe('the English a Portuguese page keeps', () => {
	it('takes out only texts the Portuguese twin has', async () => {
		let taken = 0;
		const wrong = [];
		for (const [file, source] of Object.entries(raw)) {
			if (!file.includes('/en/')) continue;
			const other = file.replace('/en/', '/pt/');
			if (!(other in raw)) continue;
			const { removed } = await englishRest(source, raw[other], file.split('/').pop());
			const pt = await run[other]();
			taken += removed.length;
			for (const path of removed) if (at(pt, path) === undefined || plain(at(pt, path))) wrong.push(`${file} ${path.join('.')}`);
		}
		expect(wrong).toEqual([]);
		expect(taken, 'the step took nothing out').toBeGreaterThan(1000);
	});

	it('keeps what Portuguese lacks, what it only partly has and what it cannot read', async () => {
		const en = "export const T = { a: 'A', b: 'B', deep: { c: 'C', d: 'D' }, e: (n: string) => n, f: 'F' };";
		const pt = "import { x } from './x';\nexport const T = { a: 'á', deep: { c: 'ç' }, e: (n: string) => n, f: x };";
		const { code, removed } = await englishRest(en, pt);
		expect(removed.map((p) => p.join('.')).sort()).toEqual(['T.a', 'T.deep.c', 'T.e']);
		for (const kept of ['B', 'D', 'F']) expect(code).toContain(`"${kept}"`);
	});
});

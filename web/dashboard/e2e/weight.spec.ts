// @ts-nocheck -- runs in Node, and reads the build's own list.
import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { expect, open, quiet, test } from './fixtures';

/**
 * How much program a first visit loads, measured on the built program: every
 * script the page asked for, packed. A limit stands just above what each page
 * loads today. When one is passed, the message names the largest scripts and
 * what is in them: load that part where it is drawn, and raise a limit only
 * with the reason in the commit. Loaded on 2026-12-31, in the order below:
 * 342, 409, 406, 409 and 338 KB.
 */
const LIMITS: { name: string; path: string; tree: boolean; kb: number }[] = [
	{ name: "the shop's list", path: '/shop/categories', tree: false, kb: 355 },
	{ name: "the shop's list, from its document", path: '/shop/categories', tree: true, kb: 425 },
	{ name: 'a daftar table', path: '/daftar/t/note', tree: false, kb: 420 },
	{ name: 'a daftar table, from its document', path: '/daftar/t/note', tree: true, kb: 425 },
	{ name: 'an ordinary page', path: '/end-users', tree: false, kb: 350 }
];

/** Heavy data that only the page drawing it may load. */
const ONLY_WHERE_DRAWN = ['worldCountries.ts', 'iranProvinces.ts'];

for (const { name, path, tree, kb } of LIMITS)
	test.describe(name, () => {
		test.use({ tree });
		test(`a first visit of ${name} stays under its size`, async ({ page, external }, info) => {
			test.skip(info.project.name !== 'chromium', 'one size for every project');
			void external;
			const scripts = new Map<string, Promise<number>>();
			page.on('response', (r) => {
				const file = new URL(r.url()).pathname;
				if (file.endsWith('.js')) scripts.set(file.replace(/^\/admin\//, ''), r.body().then((b) => gzipSync(b).length / 1024));
			});
			await open(page, path, 'light');
			await quiet(page);
			const sizes = await Promise.all([...scripts].map(async ([file, size]) => ({ file, kb: await size })));
			const holds = JSON.parse(readFileSync('.svelte-kit/chunks.json', 'utf8')) as Record<string, string[]>;
			const total = sizes.reduce((sum, s) => sum + s.kb, 0);
			const heavy = sizes
				.sort((a, b) => b.kb - a.kb)
				.slice(0, 8)
				.map((s) => `${s.kb.toFixed(0)} KB ${s.file}: ${(holds[s.file] ?? []).map((m) => m.split('/').pop()).join(', ')}`);
			const found = sizes.flatMap((s) => (holds[s.file] ?? []).filter((m) => ONLY_WHERE_DRAWN.some((h) => m.endsWith(h))));
			expect(found, `${path} loads data it does not draw`).toEqual([]);
			expect(sizes.length, 'no script was seen').toBeGreaterThan(5);
			expect(total, `${path} loads ${total.toFixed(0)} KB; the largest:\n${heavy.join('\n')}`).toBeLessThanOrEqual(kb);
		});
	});

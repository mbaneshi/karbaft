// @ts-nocheck -- runs in Node, and reads the build's own list.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { expect, open, quiet, test } from './fixtures';

/**
 * How much program a first visit loads, measured on the built program: every
 * script the page asked for, packed. A limit stands just above what each page
 * loads today. `weight.loads.json` keeps what each page's scripts held then, so
 * that a passed limit names what is new: load that part where it is drawn, and
 * raise a limit only with the reason in the commit. After a change that loads
 * something new on purpose, write the list again: `UPDATE_WEIGHT=1`, with
 * `--workers=1`. A limit is for a Persian page unless its row names a language.
 * Loaded on 2026-12-31, in the order below: 247, 269, 288, 308, 243, 283, 282,
 * 255, 342 and 390 KB.
 */
const LIMITS: { name: string; path: string; tree: boolean; kb: number; lang?: 'en' | 'pt' }[] = [
	{ name: "the shop's list", path: '/shop/categories', tree: false, kb: 260 },
	{ name: "the shop's list, from its document", path: '/shop/categories', tree: true, kb: 282 },
	{ name: 'a daftar table', path: '/daftar/t/note', tree: false, kb: 300 },
	{ name: 'a daftar table, from its document', path: '/daftar/t/note', tree: true, kb: 322 },
	{ name: 'an ordinary page', path: '/end-users', tree: false, kb: 255 },
	{ name: "a record of the shop", path: '/shop/categories/1', tree: false, kb: 295 },
	{ name: 'the site settings', path: '/settings/site', tree: false, kb: 295 },
	{ name: 'a visit report', path: '/bazdid', tree: false, kb: 268 },
	{ name: 'an ordinary page in English', path: '/end-users', tree: false, kb: 355, lang: 'en' },
	{ name: 'an ordinary page in Portuguese', path: '/end-users', tree: false, kb: 402, lang: 'pt' }
];

/** What each page's scripts held when the list was last written. */
const LIST = 'e2e/weight.loads.json';
const listed = (): Record<string, string[]> => (existsSync(LIST) ? (JSON.parse(readFileSync(LIST, 'utf8')) as Record<string, string[]>) : {});
/** A source file by its path, a library by its name. */
const named = (m: string) => {
	const at = m.replace(/^.*?\/web\/dashboard\//, '');
	return at.includes('node_modules/') ? at.replace(/^.*node_modules\/((@[^/]+\/)?[^/]+).*$/, '$1') : at.replace(/\?.*$/, '');
};

/** Heavy data that only the page drawing it may load. */
const ONLY_WHERE_DRAWN = ['worldCountries.ts', 'iranProvinces.ts'];

for (const { name, path, tree, kb, lang } of LIMITS)
	test.describe(name, () => {
		test.use({ tree });
		test(`a first visit of ${name} stays under its size`, async ({ page, external }, info) => {
			test.skip(info.project.name !== 'chromium', 'one size for every project');
			void external;
			if (lang) await page.addInitScript((l) => localStorage.setItem('karb.dashboard.lang', l), lang);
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
			const now = [...new Set(sizes.flatMap((x) => (holds[x.file] ?? []).map(named)))].filter((m) => !m.startsWith('\0')).sort();
			if (process.env.UPDATE_WEIGHT) writeFileSync(LIST, JSON.stringify({ ...listed(), [name]: now }, null, '\t') + '\n');
			const before = new Set(listed()[name] ?? []);
			const added = now.filter((m) => !before.has(m));
			const found = sizes.flatMap((s) => (holds[s.file] ?? []).filter((m) => ONLY_WHERE_DRAWN.some((h) => m.endsWith(h))));
			expect(found, `${path} loads data it does not draw`).toEqual([]);
			expect(sizes.length, 'no script was seen').toBeGreaterThan(5);
			expect(total, `${path} loads ${total.toFixed(0)} KB, the limit is ${kb}. New against ${LIST}:\n${added.join('\n') || '(nothing new: what was there grew)'}`).toBeLessThanOrEqual(kb);
		});
	});

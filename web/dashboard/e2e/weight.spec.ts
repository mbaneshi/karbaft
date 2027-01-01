// @ts-nocheck -- runs in Node, and reads the build's own list.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { expect, open, quiet, test } from './fixtures';

/**
 * How much program a first visit loads, measured on the built program: every
 * script the page asked for, packed. Each size is printed beside the mark it is
 * read against, with what is new since `weight.loads.json` was written, and a
 * passed mark says OVER. It turns nothing red: the founder's word to session 5,
 * 1 January 2027, 01:22 Tehran, was that page weight must not hold work back
 * ("there are a thousand ways to optimise it later"). What a page must not load
 * at all still fails. To write the list again: `UPDATE_WEIGHT=1`, with
 * `--workers=1`. A mark is for a Persian page unless its row names a language.
 * Written on 2026-12-31, in the order below: 247, 269, 288, 308, 243, 283, 282,
 * 255, 342 and 390 KB.
 */
/** Pieces a page without a figure or a record's history has no use for. */
const CHARTS = ['LineChart.svelte', 'BarChart.svelte', 'DonutChart.svelte', 'StackedBarChart.svelte', 'HistoryDiff.svelte', 'JsonView.svelte'];

const LIMITS: { name: string; path: string; tree: boolean; kb: number; lang?: 'en' | 'pt'; never?: string[] }[] = [
	{ name: "the shop's list", path: '/shop/categories', tree: false, kb: 260 },
	{ name: "the shop's list, from its document", path: '/shop/categories', tree: true, kb: 282 },
	// A switched-on page is to weigh what it weighs today; until then, the mark it is read against.
	{ name: 'the modules, from their document', path: '/modules', tree: true, kb: 270, never: CHARTS },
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

for (const { name, path, tree, kb, lang, never } of LIMITS)
	test.describe(name, () => {
		test.use({ tree });
		test(`a first visit of ${name} says its size`, async ({ page, external }, info) => {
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
			expect((never ?? []).filter((piece) => now.some((m) => m.endsWith(`/${piece}`))), `${path} loads pieces it does not draw`).toEqual([]);
			expect(sizes.length, 'no script was seen').toBeGreaterThan(5);
			console.log(`weight: ${name} (${path}) ${total.toFixed(0)} KB, mark ${kb}${total > kb ? `: OVER. New against ${LIST}:\n${added.join('\n') || '(nothing new: what was there grew)'}` : ''}`);
		});
	});

/**
 * A switched-on page is to weigh what it weighs today. Until it does, the mark
 * for what its first visit adds to the same page switched off. Printed only,
 * by the founder's word above.
 */
const LEFT_KB = 35;

// A page switched on in the code has no "off" left to measure against.
for (const path of ['/modules', '/shop/categories'])
	test(`switched on, ${path} says what it adds to the same page switched off`, async ({ page, external }, info) => {
		test.skip(info.project.name !== 'chromium', 'one size for every project');
		void external;
		const cdp = await page.context().newCDPSession(page);
		await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });
		let scripts = new Map<string, Promise<number>>();
		page.on('response', (r) => {
			const file = new URL(r.url()).pathname;
			if (file.endsWith('.js')) scripts.set(file, r.body().then((b) => gzipSync(b).length / 1024));
		});
		const visit = async () => {
			scripts = new Map();
			await open(page, path, 'light');
			await quiet(page);
			return (await Promise.all(scripts.values())).reduce((a, b) => a + b, 0);
		};
		const off = await visit();
		await page.addInitScript(() => localStorage.setItem('karb.screens.tree', '1'));
		const on = await visit();
		expect(on, 'the switch changed nothing: not measured').toBeGreaterThan(off);
		console.log(`weight: ${path} ${off.toFixed(0)} KB off, ${on.toFixed(0)} KB on, adds ${(on - off).toFixed(0)}, mark ${LEFT_KB}${on - off > LEFT_KB ? ': OVER' : ''}`);
	});

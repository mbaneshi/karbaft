// @ts-nocheck -- runs in Node, and reads the build's own list.
import { readFileSync } from 'node:fs';
import { expect, open, quiet, test } from './fixtures';

/**
 * A page loads only its own language's words (`scripts/vite-own-words.mjs`),
 * measured on the built program: a Persian page asks for neither other
 * language, an English page for English, a Portuguese page for its one file,
 * which holds Portuguese and the English it lacks. Persian itself stands in each
 * message file: it is the source, and the last thing a missing word falls to.
 */
const ASKS = { fa: [], en: ['en'], pt: ['pt'] };
const TITLE = { fa: 'سفارش‌ها', en: 'Orders', pt: 'Encomendas' };

/** The words files among what the page asked for, by the build's own list. */
function watch(page) {
	const files = new Set<string>();
	page.on('request', (r) => files.add(new URL(r.url()).pathname.replace(/^\/admin\//, '')));
	return {
		clear: () => files.clear(),
		asked: () => {
			const holds = JSON.parse(readFileSync('.svelte-kit/chunks.json', 'utf8')) as Record<string, string[]>;
			return ['en', 'pt'].filter((l) => [...files].some((f) => (holds[f] ?? []).some((m) => m.endsWith(`virtual:words-${l}`))));
		}
	};
}

test.beforeEach(({}, info) => test.skip(info.project.name !== 'chromium', 'the same files in every project'));

for (const lang of ['fa', 'en', 'pt'])
	test(`a page in ${lang} asks for the words of ${ASKS[lang].join(' and ') || 'no other language'}`, async ({ page, external }) => {
		void external;
		await page.addInitScript((l) => localStorage.setItem('karb.dashboard.lang', l), lang);
		const words = watch(page);
		await open(page, '/shop/orders', 'light');
		await quiet(page);
		await expect(page.locator('h1')).toHaveText(TITLE[lang]);
		expect(words.asked()).toEqual(ASKS[lang]);
	});

test('switching the language on the account page fetches the other words and shows a whole page', async ({ page, external }) => {
	void external;
	const errors: string[] = [];
	page.on('pageerror', (e) => errors.push(e.message));
	const words = watch(page);
	await open(page, '/account', 'light');
	await quiet(page);
	expect(words.asked()).toEqual([]);
	words.clear();
	await page.getByRole('button', { name: 'English' }).click();
	await expect(page.locator('html')).toHaveAttribute('dir', 'ltr');
	await expect(page.locator('h1')).toHaveText(/^[\x20-\x7e]+$/);
	await quiet(page);
	expect(words.asked()).toEqual(['en']);
	expect(errors).toEqual([]);
});

for (const lang of ['fa', 'en', 'pt'])
	test(`the page's head asks for the words of ${lang} without waiting for the program`, async ({ page, external }) => {
		void external;
		await page.addInitScript((l) => localStorage.setItem('karb.dashboard.lang', l), lang);
		// The program never starts: whatever is asked for, the page itself asked.
		await page.route('**/_app/immutable/entry/*.js', (r) => r.abort());
		const words = watch(page);
		await page.goto('/admin/shop/orders');
		await page.waitForLoadState('load');
		await expect.poll(() => words.asked()).toEqual(ASKS[lang]);
	});

test('the page’s head asks for its font without waiting for the program', async ({ page, external }) => {
	void external;
	await page.route('**/_app/immutable/entry/*.js', (r) => r.abort());
	const asked: string[] = [];
	page.on('request', (r) => asked.push(new URL(r.url()).pathname));
	await page.goto('/admin/shop/orders');
	await page.waitForLoadState('load');
	await expect.poll(() => asked).toContain('/admin/fonts/Vazirmatn.woff2');
});

import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/** Shared parts in a language written from the left, whose words are longer. */
const speak = (page: Page, lang: string) => page.addInitScript((l) => localStorage.setItem('karb.dashboard.lang', l), lang);

test('a badge is one line while its place has room, and wraps inside a narrower one', async ({ page, external: _ }) => {
	await open(page, '/dev-kit/catalog/badge', 'light');
	const badge = page.locator('[data-fixture=warning] .badge');
	await expect(badge).toBeVisible();
	await page.evaluate(() => document.fonts.ready);
	/** The badge beside a text in a row, in a box this wide. */
	const at = (width: number) =>
		badge.evaluate((el, w) => {
			el.textContent = 'À espera de confirmação da pessoa responsável';
			const box = document.createElement('div');
			box.style.cssText = `display:flex;flex-wrap:wrap;gap:8px;inline-size:${w}px`;
			const name = document.createElement('span');
			name.style.flex = '1';
			name.textContent = 'Maria';
			el.replaceWith(box);
			box.append(name, el);
			const lines = Math.round((el.clientHeight - 3) / parseFloat(getComputedStyle(el).lineHeight));
			const over = box.scrollWidth - box.clientWidth;
			box.replaceWith(el);
			return { lines, over };
		}, width);
	expect(await at(600)).toEqual({ lines: 1, over: 0 });
	expect(await at(160)).toEqual({ lines: 3, over: 0 });
});

for (const [lang, side] of [
	['fa', 'right'],
	['pt', 'left']
] as const)
	test(`the assistant's empty message box starts on the ${side} in ${lang}`, async ({ page, external: _ }) => {
		await speak(page, lang);
		await page.setViewportSize({ width: 1280, height: 800 });
		await page.route('**/v1/agent/**', (route) => route.fulfill({ json: { items: [] } }));
		await open(page, '/agent', 'light');
		const box = page.locator('form textarea');
		await expect(box).toBeVisible();
		await page.locator('form', { has: page.locator('textarea') }).screenshot({ path: `test-results/box-${lang}.png` });
		expect(await box.evaluate((el) => getComputedStyle(el).direction)).toBe(side === 'right' ? 'rtl' : 'ltr');
	});

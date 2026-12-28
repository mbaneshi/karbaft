import { expect, test, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };
import { makeStoredPage } from './db.mjs';

/**
 * Endless movement (`motion: floating`) and the page's one button that stops
 * it: it moves by itself, a press from the keyboard puts the block back in its
 * place, the choice holds on the next load, and a visitor who asked for less
 * motion gets neither.
 */
const SITES = brands as unknown as Record<string, { port: number }>;
const origin = `http://127.0.0.1:${SITES['karbaft'].port}`;
const sections = [
	{ blocks: [{ id: 'fl-head', type: 'heading', props: { text: 'شناور', level: 1 } }] },
	{ blocks: [{ id: 'fl-go', type: 'button', props: { label: 'رزرو', href: '/' }, style: { motion: 'floating' } }] }
];

test.beforeAll(async ({ playwright }) => {
	const request = await playwright.request.newContext();
	const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	await makeStoredPage(request, 'karbaft', origin, 'floating', 'شناور', sections);
	await request.dispose();
});

const moving = (page: Page) => page.evaluate(() => document.querySelector('[id="fl-go"]')!.getAnimations().length);

for (const width of [360, 1280]) {
	test(`the stop button stops endless movement at ${width}`, async ({ page }) => {
		await page.setViewportSize({ width, height: 800 });
		await page.goto(`${origin}/floating`);
		const stop = page.locator('button[data-motion-stop]');
		await expect(stop).toHaveAttribute('aria-pressed', 'false');
		expect(await moving(page)).toBe(1);
		await stop.focus();
		await page.keyboard.press('Enter');
		await expect(stop).toHaveAttribute('aria-pressed', 'true');
		expect(await moving(page)).toBe(0);
		await page.reload();
		await expect(stop).toHaveAttribute('aria-pressed', 'true');
		expect(await moving(page)).toBe(0);
		await stop.click();
		expect(await moving(page)).toBe(1);
		expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
	});
}

test('a visitor who asked for less motion gets none, and no button', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await page.goto(`${origin}/floating`);
	expect(await moving(page)).toBe(0);
	await expect(page.locator('button[data-motion-stop]')).toBeHidden();
});

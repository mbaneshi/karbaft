import { expect, test, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };
import { addAdmin } from './user.mjs';

/**
 * The drawing block (`docs/superpowers/specs/2026-12-22-ui-shape-drawings.md`)
 * in a real engine: what a drawing rests on is what a visitor without motion
 * sees (guarantee 3), and the gallery of every drawing at that frame, at two
 * widths and two modes.
 */

const SITES = brands as unknown as Record<string, { port: number }>;
const BRAND = 'karbaft';
const origin = `http://127.0.0.1:${SITES[BRAND].port}`;
const NAMES = ['tooth', 'route', 'thread'];

const sections = NAMES.map((name) => ({ blocks: [{ id: `dr-${name}`, type: 'drawing', props: { name, start: 'load' } }] }));

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	const request = await playwright.request.newContext();
	if ((await request.get(`${origin}/drawings`)).status() !== 200) {
		const { username, password } = addAdmin(BRAND);
		const login = await request.post(`${origin}/v1/auth/login`, { data: { username, password } });
		expect(login.status()).toBe(204);
		const res = await request.post(`${origin}/v1/entities/page`, {
			data: { data: { slug: 'drawings', title: 'نقاشی‌ها', published: true, doc: { sections } } }
		});
		expect(res.ok(), await res.text()).toBe(true);
	}
	await request.dispose();
});

async function open(browser: Browser, width: number, reducedMotion: 'reduce' | 'no-preference', colorScheme: 'light' | 'dark') {
	const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion, colorScheme, locale: 'fa-IR' });
	const page = await context.newPage();
	await page.route(
		(url) => url.origin !== origin,
		(route) => route.abort()
	);
	await page.goto(`${origin}/drawings`);
	await page.evaluate(() => document.fonts.ready);
	return { page, close: () => context.close() };
}

const shot = async (page: Page, name: string) => page.locator(`#dr-${name} svg`).screenshot();

/** The pixels of two PNGs that differ to the eye: more than 16 of 255 in a channel (an edge may be smoothed one shade apart). */
async function differing(page: Page, a: Buffer, b: Buffer) {
	return page.evaluate(
		async (urls) => {
			const pixels = await Promise.all(
				urls.map(async (url) => {
					const bitmap = await createImageBitmap(await (await fetch(url)).blob());
					const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
					const context = canvas.getContext('2d')!;
					context.drawImage(bitmap, 0, 0);
					return context.getImageData(0, 0, bitmap.width, bitmap.height).data;
				})
			);
			const [x, y] = pixels;
			if (x.length !== y.length) return -1;
			let count = 0;
			for (let i = 0; i < x.length; i += 4) if ([0, 1, 2].some((c) => Math.abs(x[i + c] - y[i + c]) > 16)) count++;
			return count;
		},
		[a, b].map((png) => `data:image/png;base64,${png.toString('base64')}`)
	);
}

test('a drawing rests on the picture a visitor without motion sees', async ({ browser }) => {
	for (const scheme of ['light', 'dark'] as const) {
		const moving = await open(browser, 1280, 'no-preference', scheme);
		const still = await open(browser, 1280, 'reduce', scheme);
		const drawing = () => document.getAnimations().filter((a) => (a.effect as KeyframeEffect).target?.closest('svg.drawing')).length;
		expect(await moving.page.evaluate(drawing)).toBeGreaterThan(0);
		expect(await still.page.evaluate(drawing)).toBe(0);
		// Only the drawings' own: the header's edge moves for ever.
		await moving.page.evaluate(() =>
			document
				.getAnimations()
				.filter((a) => (a.effect as KeyframeEffect).target?.closest('svg.drawing'))
				.forEach((a) => a.finish())
		);
		for (const name of NAMES) {
			const [ended, whole] = [await shot(moving.page, name), await shot(still.page, name)];
			expect(await differing(still.page, ended, whole), `${scheme} ${name}`).toBe(0);
		}
		await moving.close();
		await still.close();
	}
});

test('the gallery of drawings at rest', async ({ browser }) => {
	for (const width of [360, 1280])
		for (const scheme of ['light', 'dark'] as const) {
			const { page, close } = await open(browser, width, 'reduce', scheme);
			expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBe(0);
			await expect(page.locator('main')).toHaveScreenshot(`drawings-${width}-${scheme}.png`);
			await close();
		}
});

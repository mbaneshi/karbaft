import { expect, test, type APIRequestContext, type Browser } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * The header that stays (UI primitives 5-2, #670): from the tablet screen up
 * the header is still in view after scrolling, a link to a place in the page
 * is not hidden under it, and on a phone it scrolls away as before.
 */
const SITE = `http://127.0.0.1:${(brands as unknown as Record<string, { port: number }>).karbaft.port}`;

const paragraphs = Array.from({ length: 30 }, (_, i) => ({
	id: `line-${i}`,
	type: 'paragraph',
	props: { text: `بند ${(i + 1).toLocaleString('fa-IR')}` }
}));

async function login(request: APIRequestContext) {
	const res = await request.post(`${SITE}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(res.status()).toBe(204);
}

async function setStay(request: APIRequestContext, stay: boolean) {
	const current = await (await request.get(`${SITE}/v1/settings/chrome`)).json();
	const res = await request.put(`${SITE}/v1/settings/chrome`, {
		data: { value: { ...current.value, header_stay: stay }, version: current.version }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	const request = await playwright.request.newContext();
	await login(request);
	if ((await request.get(`${SITE}/long`)).status() !== 200) {
		const res = await request.post(`${SITE}/v1/entities/page`, {
			data: { data: { slug: 'long', title: 'بلند', published: true, doc: { sections: [{ blocks: paragraphs }] } } }
		});
		expect(res.ok(), await res.text()).toBe(true);
	}
	await setStay(request, true);
	await request.dispose();
});

// The proof site is shared: leave it as the other tests expect it.
test.afterAll(async ({ playwright }) => {
	const request = await playwright.request.newContext();
	await login(request);
	await setStay(request, false);
	await request.dispose();
});

async function open(browser: Browser, width: number, height: number, path = '/long') {
	const context = await browser.newContext({ viewport: { width, height }, reducedMotion: 'reduce', locale: 'fa-IR' });
	const page = await context.newPage();
	await page.goto(`${SITE}${path}`);
	await page.evaluate(() => document.fonts.ready);
	return { page, context };
}

test('on a wide screen the header is still there after scrolling', async ({ browser }) => {
	const { page, context } = await open(browser, 1280, 720);
	await page.mouse.wheel(0, 2000);
	await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(200);
	const nav = (await page.locator('.site-nav').boundingBox())!;
	expect(nav.y).toBeCloseTo(0, 0);
	await expect(page).toHaveScreenshot('stays-scrolled-1280.png');
	await context.close();
});

test('a link to a place in the page is not hidden under the header', async ({ browser }) => {
	const { page, context } = await open(browser, 1280, 720, '/long#line-15');
	await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
	const nav = (await page.locator('.site-nav').boundingBox())!;
	const target = (await page.locator('#line-15').boundingBox())!;
	expect(target.y).toBeGreaterThanOrEqual(nav.y + nav.height);
	await context.close();
});

for (const [name, width, height] of [['a phone', 360, 740], ['a short wide screen', 900, 420]] as const)
	test(`on ${name} the header scrolls away as before`, async ({ browser }) => {
		const { page, context } = await open(browser, width, height);
		await page.mouse.wheel(0, 2000);
		await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(200);
		expect((await page.locator('.site-nav').boundingBox())!.y).toBeLessThan(0);
		if (width === 360) await expect(page).toHaveScreenshot('scrolls-away-360.png');
		await context.close();
	});

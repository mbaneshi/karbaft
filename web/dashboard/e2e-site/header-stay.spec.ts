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
	await save(request, 'header', { stay });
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

async function save(request: APIRequestContext, group: string, patch: Record<string, unknown>) {
	const current = await (await request.get(`${SITE}/v1/settings/${group}`)).json();
	const res = await request.post(`${SITE}/v1/commands/settings.update`, {
		data: { group, value: { ...current.value, ...patch }, version: current.version }
	});
	expect(res.ok(), await res.text()).toBe(true);
	return current.value;
}

const longMenu = Array.from({ length: 12 }, (_, i) => ({ label: `خدمت شمارهٔ ${(i + 1).toLocaleString('fa-IR')}`, href: `/s${i}` }));

for (const header_variant of ['bar', 'centered'] as const)
	for (const fold_menu of [false, true])
		test(`a ${header_variant} header with a long menu${fold_menu ? ', folded on phones' : ''}, stays as one row and covers no target`, async ({
			browser,
			playwright
		}) => {
			const request = await playwright.request.newContext();
			await login(request);
			const chrome = await save(request, 'chrome', {
				header_variant,
				menu: longMenu,
				header_cta_label: 'نوبت',
				header_cta_href: '/nobat'
			});
			const phone = await save(request, 'phone', { fold_menu });
			try {
				for (const width of [768, 1280]) {
					const { page, context } = await open(browser, width, 720, '/long#line-15');
					await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
					const nav = (await page.locator('.site-nav').boundingBox())!;
					expect(nav.y, `${width}`).toBeCloseTo(0, 0);
					expect(nav.height, `${width}`).toBeLessThanOrEqual(80);
					expect((await page.locator('#line-15').boundingBox())!.y, `${width}`).toBeGreaterThanOrEqual(nav.height);
					expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
					// The header's button does not scroll out of sight with the row.
					const button = (await page.locator('.site-nav .btn:not(.mode-switch):visible').first().boundingBox())!;
					expect(button.x, `${width}`).toBeGreaterThanOrEqual(0);
					expect(button.x + button.width, `${width}`).toBeLessThanOrEqual(width);
					// Every link is still reachable: the row scrolls to it.
					const last = page.locator('.site-nav a', { hasText: longMenu[11].label });
					await last.focus();
					const box = (await last.boundingBox())!;
					expect(box.x, `${width}`).toBeGreaterThanOrEqual(0);
					expect(box.x + box.width, `${width}`).toBeLessThanOrEqual(width);
					// Tabbing through the row, no focused link lies under the pinned button.
					await page.locator('.site-nav a.brand').first().focus();
					for (let i = 0; i < longMenu.length; i++) {
						await page.keyboard.press('Tab');
						const hidden = await page.evaluate(() => {
							const link = document.activeElement as HTMLElement;
							if (!link.closest('.site-nav') || link.matches('.btn')) return null;
							const b = [...document.querySelectorAll<HTMLElement>('.site-nav .btn:not(.mode-switch)')]
								.find((e) => e.offsetParent)!
								.getBoundingClientRect();
							const l = link.getBoundingClientRect();
							return l.left < b.right - 1 && l.right > b.left + 1 ? link.textContent : null;
						});
						expect(hidden, `${width}`).toBeNull();
					}
					await context.close();
				}
			} finally {
				const { header_variant: v, menu, header_cta_label, header_cta_href } = chrome;
				await save(request, 'chrome', {
					header_variant: v,
					menu,
					header_cta_label: header_cta_label ?? null,
					header_cta_href: header_cta_href ?? null
				});
				await save(request, 'phone', { fold_menu: phone.fold_menu ?? false });
				await request.dispose();
			}
		});

/**
 * The header's text lines up with the page column when there is room and gives
 * the room back when the menu needs it: a menu of nine items is as high as one
 * of five at 1280 px, staying and not. (Staying needs a window at least as high
 * as the tablet limit.)
 */
const words = ['خانه', 'خدمات ما', 'نمونه کارها', 'دربارهٔ ما', 'تماس با ما', 'وبلاگ', 'پرسش‌های متداول', 'قیمت‌ها', 'همکاران'];

for (const stay of [false, true])
	test(`a menu of nine items is as high as one of five at 1280${stay ? ', staying' : ''}`, async ({ browser, playwright }) => {
		const request = await playwright.request.newContext();
		await login(request);
		const chrome = await save(request, 'chrome', { header_variant: 'bar', header_cta_label: 'نوبت', header_cta_href: '/nobat' });
		await setStay(request, stay);
		try {
			const heights: number[] = [];
			for (const n of [5, 9]) {
				await save(request, 'chrome', { menu: words.slice(0, n).map((label, i) => ({ label, href: `/s${i}` })) });
				const { page, context } = await open(browser, 1280, 800);
				heights.push(Math.round((await page.locator('.site-nav').boundingBox())!.height));
				await context.close();
			}
			expect(heights[1], `${heights}`).toBe(heights[0]);
		} finally {
			const { header_variant: v, menu, header_cta_label, header_cta_href } = chrome;
			await save(request, 'chrome', { header_variant: v, menu, header_cta_label: header_cta_label ?? null, header_cta_href: header_cta_href ?? null });
			await setStay(request, true);
			await request.dispose();
		}
	});

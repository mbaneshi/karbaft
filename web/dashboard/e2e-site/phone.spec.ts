import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * The call and book bar of a phone screen (the `phone` settings, #670), on
 * the dental pack: it stays at the bottom at 360 px, never covers the last
 * field or the footer's links, hides while a field has focus, and is not
 * there from the tablet screen up. Its own site (port 4311): the other specs
 * must never see the bar.
 */
const ORIGIN = 'http://127.0.0.1:4311';
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const ON = { action_bar: true, bar_phone: '071-3000 1000', bar_book_href: '/nobat' };

let admin: APIRequestContext;

async function save(group: string, value: unknown) {
	const current = await (await admin.get(`${ORIGIN}/v1/settings/${group}`)).json();
	const res = await admin.post(`${ORIGIN}/v1/commands/settings.update`, {
		data: { group, value, version: current.version }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

async function open(browser: Browser, path: string, width = 360, mode: 'light' | 'dark' = 'light') {
	const context = await browser.newContext({
		viewport: { width, height: 740 },
		colorScheme: mode,
		reducedMotion: 'reduce',
		locale: 'fa-IR',
		timezoneId: 'Asia/Tehran'
	});
	const page = await context.newPage();
	const external: string[] = [];
	await page.route(
		(url) => url.origin !== ORIGIN,
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	await page.goto(`${ORIGIN}${path}`);
	await page.evaluate(() => document.fonts.ready);
	return { page, context, external };
}

const toEnd = (page: Page) => page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
const box = async (page: Page, selector: string) => (await page.locator(selector).boundingBox())!;

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	admin = await playwright.request.newContext();
	const login = await admin.post(`${ORIGIN}/v1/auth/login`, {
		data: { username: 'admin', password: 'e2e-password-123' }
	});
	expect(login.status()).toBe(204);
	await save('phone', ON);
});

test.afterAll(async () => {
	await admin.dispose();
});

test('at 360 the bar stays at the bottom, and it is not there at 1280', async ({ browser }) => {
	const phone = await open(browser, '/contact');
	for (const y of [0, 400, 100000]) {
		await phone.page.evaluate((y) => window.scrollTo(0, y), y);
		const bar = await box(phone.page, '.action-bar');
		expect(Math.round(bar.y + bar.height)).toBe(740);
	}
	expect(await phone.page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
	expect(phone.external).toEqual([]);
	await phone.context.close();
	const wide = await open(browser, '/contact', 1280);
	await expect(wide.page.locator('.action-bar')).toBeHidden();
	await toEnd(wide.page);
	await expect(wide.page).toHaveScreenshot('no-bar-end-of-page-1280.png');
	await wide.context.close();
});

for (const mode of ['light', 'dark'] as const)
	test(`the last field and the footer's links end above the bar: ${mode}`, async ({ browser }) => {
		const { page, context } = await open(browser, '/contact', 360, mode);
		await toEnd(page);
		const bar = await box(page, '.action-bar');
		const links = page.locator('.site-footer a');
		expect(await links.count()).toBeGreaterThan(0);
		for (const link of await links.all()) {
			const b = (await link.boundingBox())!;
			expect(b.y + b.height).toBeLessThanOrEqual(bar.y + 0.5);
		}
		await expect(page).toHaveScreenshot(`bar-end-of-page-360-${mode}.png`);
		// The form's last field, scrolled to by the browser, lands above the bar.
		const field = page.locator('form.lead :is(input:not([type=hidden]), textarea, select):visible').last();
		await page.evaluate(() => window.scrollTo(0, 0));
		await field.evaluate((e) => e.scrollIntoView({ block: 'end' }));
		const f = (await field.boundingBox())!;
		expect(f.y + f.height).toBeLessThanOrEqual((await box(page, '.action-bar')).y + 0.5);
		// While a field has focus the bar is out of the way.
		await field.focus();
		await expect(page.locator('.action-bar')).toBeHidden();
		await field.blur();
		await expect(page.locator('.action-bar')).toBeVisible();
		await context.close();
	});

test('the booking page offers only the call, across the bar', async ({ browser }) => {
	const { page, context } = await open(browser, '/nobat');
	await expect(page.locator('.bar-book')).toBeHidden();
	expect((await box(page, '.bar-call')).width).toBeGreaterThan(300);
	await context.close();
});

test('the longest labels fit, and one target makes one wide button', async ({ browser }) => {
	await save('phone', { ...ON, bar_call_label: 'همین حالا زنگ زد', bar_book_label: 'رزرو وقت معاینه' });
	let at = await open(browser, '/contact');
	const bar = await box(at.page, '.action-bar');
	for (const s of ['.bar-call', '.bar-book']) {
		const b = await box(at.page, s);
		expect(b.x).toBeGreaterThanOrEqual(bar.x);
		expect(b.x + b.width).toBeLessThanOrEqual(bar.x + bar.width);
		expect(await at.page.locator(s).evaluate((e) => e.scrollWidth <= e.clientWidth)).toBe(true);
	}
	await at.context.close();
	await save('phone', { action_bar: true, bar_phone: ON.bar_phone });
	at = await open(browser, '/contact');
	await expect(at.page.locator('.bar-book')).toHaveCount(0);
	expect((await box(at.page, '.bar-call')).width).toBeGreaterThan(300);
	await at.context.close();
	await save('phone', ON);
});

test('the bar is there only while it has a button to show, and booking leads', async ({ browser }) => {
	const phone = { action_bar: true, bar_phone: ON.bar_phone };
	const booking = { action_bar: true, bar_book_href: ON.bar_book_href };
	// The buttons seen on a page without a booking block, then on the one with it.
	const cases = [
		{ set: ON, contact: ['.bar-call', '.bar-book'], nobat: ['.bar-call'] },
		{ set: phone, contact: ['.bar-call'], nobat: ['.bar-call'] },
		{ set: booking, contact: ['.bar-book'], nobat: [] }
	];
	for (const c of cases) {
		await save('phone', c.set);
		for (const [path, want] of [['/contact', c.contact], ['/nobat', c.nobat]] as const) {
			const { page, context } = await open(browser, path);
			const label = `${JSON.stringify(c.set)} ${path}`;
			expect(await page.locator('.action-bar').isVisible(), label).toBe(want.length > 0);
			for (const s of ['.bar-call', '.bar-book']) expect(await page.locator(s).isVisible(), `${label} ${s}`).toBe(want.includes(s as never));
			await context.close();
		}
	}
	// Both shown: the call is the quiet one. Alone it is the main one.
	const ground = (page: Page, s: string) => page.locator(s).evaluate((e) => getComputedStyle(e).backgroundColor);
	await save('phone', ON);
	let at = await open(browser, '/contact');
	expect(await ground(at.page, '.bar-call')).toBe('rgba(0, 0, 0, 0)');
	const main = await ground(at.page, '.bar-book');
	expect(main).not.toBe('rgba(0, 0, 0, 0)');
	await at.context.close();
	at = await open(browser, '/nobat');
	expect(await ground(at.page, '.bar-call')).toBe(main);
	await at.context.close();
	// Neither a number nor an address: there is no bar to switch on.
	const current = await (await admin.get(`${ORIGIN}/v1/settings/phone`)).json();
	const refused = await admin.post(`${ORIGIN}/v1/commands/settings.update`, {
		data: { group: 'phone', value: { action_bar: true }, version: current.version }
	});
	expect(refused.ok()).toBe(false);
});

test('axe is clean on the bar under three brands, light and dark', async ({ browser }) => {
	for (const id of BRANDS) {
		await save('theme', brands[id].theme);
		for (const mode of ['light', 'dark'] as const) {
			const { page, context } = await open(browser, '/contact', 360, mode);
			const axe = await new AxeBuilder({ page }).include('.action-bar').analyze();
			expect(
				axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
				`${id} ${mode}: axe`
			).toEqual([]);
			await context.close();
		}
	}
});

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };
import { settled } from './settled';

/**
 * The call and book bar of a phone screen (the `phone` settings, #670), on
 * the dental pack: it stays at the bottom at 360 px, never covers the last
 * field or the footer's links, hides while a field has focus, and is not
 * there from the tablet screen up. Its own site (port 4313): the other specs
 * must never see the bar.
 */
const ORIGIN = 'http://127.0.0.1:4313';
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

// ---- The folded menu ---------------------------------------------------------

const nav = (page: Page) => page.locator('nav.site-nav');
const toggle = (page: Page) => page.locator('.fold-toggle');

test('with the menu folded, the header is one row at 360 and nothing overflows', async ({ browser }) => {
	await save('phone', { ...ON, fold_menu: true });
	const { page, context, external } = await open(browser, '/');
	const bar = await box(page, 'nav.site-nav');
	const brand = await box(page, 'nav.site-nav .brand');
	expect(bar.height).toBeLessThan(brand.height + 24);
	const button = await box(page, '.fold-toggle');
	const action = await box(page, 'nav.site-nav > .btn');
	// Name, the one action, the menu button, from the inline start (right to left
	// here), none on top of another, and the name keeps room to be read.
	expect(action.x + action.width).toBeLessThanOrEqual(brand.x + 0.5);
	expect(button.x + button.width).toBeLessThanOrEqual(action.x + 0.5);
	expect(action.height).toBeGreaterThanOrEqual(44);
	expect(brand.width).toBeGreaterThanOrEqual(100);
	expect(button.height).toBeGreaterThanOrEqual(44);
	expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
	expect(external).toEqual([]);
	await context.close();
});

/** The vertical centre of a box. */
const mid = (b: { y: number; height: number }) => b.y + b.height / 2;

test('the menu button and the header button share one centre, with a tall brand and with a long name', async ({ browser }) => {
	await save('phone', { ...ON, fold_menu: true });
	for (const css of [
		'', // the brand as the theme draws it
		'.site-nav .brand{font-size:1.9rem;line-height:1.7}', // a font whose line is taller than 44 px (law office, crafts)
		'.site-nav .brand-name{white-space:normal;max-inline-size:8rem}' // a name on two lines
	]) {
		const { page, context } = await open(browser, '/');
		if (css) await page.addStyleTag({ content: css });
		const bar = await box(page, 'nav.site-nav');
		const button = await box(page, '.fold-toggle');
		const action = await box(page, 'nav.site-nav > .btn');
		// The two buttons stand on one line: their centres are within a pixel of each other,
		// and the menu button stays inside the header, above its 3 px line.
		expect(Math.abs(mid(button) - mid(action)), css || 'plain').toBeLessThanOrEqual(1);
		expect(button.y + button.height, css || 'plain').toBeLessThanOrEqual(bar.y + bar.height - 3 + 0.5);
		await context.close();
	}
});

for (const mode of ['light', 'dark'] as const)
	test(`the menu opens and closes from the keyboard: ${mode}`, async ({ browser }) => {
		const { page, context } = await open(browser, '/', 360, mode);
		const link = page.locator('.site-menu a').first();
		await expect(link).toBeHidden();
		const closed = await box(page, '.fold-toggle');
		await toggle(page).focus();
		await page.keyboard.press('Enter');
		await expect(link).toBeVisible();
		// The button stays where it was pressed: the open menu grows under it.
		expect(Math.abs(mid(await box(page, '.fold-toggle')) - mid(closed))).toBeLessThanOrEqual(1);
		// Name and state, as a screen reader gets them.
		await expect(nav(page)).toMatchAriaSnapshot(`
			- navigation "اصلی":
			  - link
			  - link "نوبت"
			  - group:
			    - text: منو
			    - link "خانه"
		`);
		// The focus ring is drawn on the menu button.
		await toggle(page).focus();
		expect(await toggle(page).evaluate((e) => getComputedStyle(e).outlineStyle)).toBe('solid');
		await settled(page);
		await expect(page).toHaveScreenshot(`menu-open-360-${mode}.png`);
		const axe = await new AxeBuilder({ page }).include('nav.site-nav').analyze();
		expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`)).toEqual([]);
		await page.keyboard.press('Tab');
		await expect(link).toBeFocused();
		await toggle(page).focus();
		await page.keyboard.press('Space');
		await expect(link).toBeHidden();
		await page.keyboard.press('Tab');
		expect(await page.evaluate(() => !!document.activeElement?.closest('nav.site-nav'))).toBe(false);
		await context.close();
	});

/** WCAG contrast of an element's text on its own fill, whatever colour syntax the theme uses. */
const contrast = (page: Page, selector: string) =>
	page.locator(selector).evaluate((e) => {
		const canvas = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
		const light = (colour: string) => {
			canvas.clearRect(0, 0, 1, 1);
			canvas.fillStyle = colour;
			canvas.fillRect(0, 0, 1, 1);
			const [r, g, b] = [...canvas.getImageData(0, 0, 1, 1).data].map((v) => {
				const c = v / 255;
				return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
			});
			return 0.2126 * r + 0.7152 * g + 0.0722 * b;
		};
		const style = getComputedStyle(e);
		const [a, b] = [light(style.color), light(style.backgroundColor)].sort((x, y) => y - x);
		return (a + 0.05) / (b + 0.05);
	});

test("the header button's words are readable in the open menu, three brands, light and dark", async ({ browser }) => {
	await save('phone', { ...ON, fold_menu: true });
	for (const id of BRANDS) {
		await save('theme', brands[id].theme);
		for (const mode of ['light', 'dark'] as const) {
			const { page, context } = await open(browser, '/', 360, mode);
			await toggle(page).click();
			expect(await contrast(page, 'nav.site-nav > .btn'), `${id} ${mode}`).toBeGreaterThanOrEqual(4.5);
			await context.close();
		}
	}
});

test('at 1280 a folded header lays out as the plain one', async ({ browser }) => {
	// Where each link and the switch sit, ordered by place: the folded header
	// has the switch earlier in the document.
	const layout = async () => {
		const { page, context } = await open(browser, '/', 1280);
		await expect(toggle(page)).toBeHidden();
		const parts = [];
		for (const part of await nav(page).locator('a:visible, .mode-switch').all()) {
			const b = (await part.boundingBox())!;
			parts.push([Math.round(b.x), Math.round(b.y), Math.round(b.width), Math.round(b.height)]);
		}
		const height = Math.round((await box(page, 'nav.site-nav')).height);
		await context.close();
		return { parts: parts.sort((a, b) => a[1] - b[1] || a[0] - b[0]), height };
	};
	for (const header_variant of ['bar', 'centered']) {
		const chrome = await (await admin.get(`${ORIGIN}/v1/settings/chrome`)).json();
		await save('chrome', { ...chrome.value, header_variant });
		await save('phone', { ...ON, fold_menu: true });
		const folded = await layout();
		await save('phone', ON);
		// The plain header has no toggle at all, so `layout` holds for it too.
		expect(folded, header_variant).toEqual(await layout());
	}
	await save('phone', { ...ON, fold_menu: true });
	const { page, context } = await open(browser, '/', 1280);
	await expect(page.locator('.site-nav')).toHaveScreenshot('folded-header-1280.png');
	await context.close();
	await save('phone', ON);
});

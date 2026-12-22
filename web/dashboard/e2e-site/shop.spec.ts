import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { SHOP_PORT } from '../playwright.site.config';
import { addAdmin } from './user.mjs';

/**
 * The store's public pages (shop step 1): the mobile-shop pack applied as it
 * is, with its drawn product pictures (serve-shop.mjs). The grid, a filtered
 * grid and a product's page at light and dark × 360 and 1280 px: right to
 * left, no sideways scroll, axe clean, nothing loaded from another host, no
 * script but the site's own chrome (under 2 KiB), every picture drawn, cards
 * of one width in rows of two (phone) and four (desktop). Screenshots of the
 * grid and the product page at light 360 and light 1280 (4 baselines).
 *
 * Then every look in turn (the admin is made at run time, user.mjs): each
 * must still draw the cards as an even grid.
 */

const origin = `http://127.0.0.1:${SHOP_PORT}`;
const PRODUCT = '/products/galaxy-a55-128';
const PAGES = [
	['grid', '/products'],
	['found', '/products?category=phones&q=128&sort=cheapest&min=10000000&stock=1'],
	['product', PRODUCT]
] as const;
const LOOKS = ['classic', 'soft', 'minimal', 'civic', 'editorial', 'bento', 'neo', 'nature', 'haft-rang', 'girih', 'orosi'] as const;

/** Loads `path` with every picture decoded; the requests that left the site. */
async function open(page: Page, path: string): Promise<string[]> {
	const external: string[] = [];
	await page.route(
		(url) => url.origin !== origin,
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	const res = await page.goto(`${origin}${path}`);
	expect(res?.status(), `${path}: status`).toBe(200);
	await page.evaluate(() => document.fonts.ready);
	await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {})))));
	return external;
}

/** The priced cards: how many share the first row, and the widths that occur. */
async function grid(page: Page): Promise<{ cards: number; perRow: number; widths: number[] }> {
	return page.evaluate(() => {
		const boxes = [...document.querySelectorAll('main .shop-grid > .shop-card')].map((el) => el.getBoundingClientRect());
		const top = boxes[0]?.top;
		return {
			cards: boxes.length,
			perRow: boxes.filter((b) => Math.abs(b.top - top) < 1).length,
			widths: [...new Set(boxes.map((b) => Math.round(b.width)))]
		};
	});
}

test.describe.configure({ mode: 'serial' });

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`the store in RTL at 360 and 1280: ${mode}, ${width} px`, async ({ browser }) => {
			for (const [name, path] of PAGES) {
				const context = await browser.newContext({
					viewport: { width, height: 900 },
					colorScheme: mode,
					reducedMotion: 'reduce',
					locale: 'fa-IR',
					timezoneId: 'Asia/Tehran'
				});
				const page = await context.newPage();
				const external = await open(page, path);
				expect(await page.evaluate(() => document.documentElement.dir), `${name}: direction`).toBe('rtl');
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, `${name}: no sideways scroll`).toBeLessThanOrEqual(inner);
				// Every product has a picture, and each one is drawn.
				const pictures = await page.evaluate(() => [...document.querySelectorAll('main img')].map((i) => (i as HTMLImageElement).naturalWidth));
				expect(pictures.length, `${name}: pictures`).toBeGreaterThan(0);
				expect(pictures.filter((w) => w === 0), `${name}: pictures that did not load`).toEqual([]);
				expect(await page.locator('main .shop-photo svg').count(), `${name}: no product without a picture`).toBe(0);
				// The listing needs no script: only the site's own chrome is there.
				const script = await page.evaluate(() =>
					[...document.querySelectorAll('script:not([src]):not([data-bazdid]):not([type="application/ld+json"])')].reduce((n, s) => n + new TextEncoder().encode(s.textContent ?? '').length, 0)
				);
				expect(script, `${name}: inline script bytes`).toBeLessThan(2048);
				expect(await page.locator('main script:not([type="application/ld+json"])').count(), `${name}: no script in the page's own part`).toBe(0);
				if (name === 'grid') {
					const g = await grid(page);
					expect(g.cards, 'the ten priced products').toBe(10);
					expect(g.perRow, 'cards in a row').toBe(width === 360 ? 2 : 4);
					expect(g.widths.length, `cards of one width (${g.widths.join(', ')})`).toBe(1);
					// The two repairs (priced 0) have their own list, away from the grid.
					await expect(page.locator('main .shop-services .shop-service')).toHaveCount(2);
					await expect(page.locator('main .shop-grid a[href="/products/screen-replacement"]')).toHaveCount(0);
				}
				if (name === 'found') {
					// 128 GB phones in stock from 10 million toman, cheapest first.
					const found = await page.locator('main .shop-grid .card-link').evaluateAll((links) => links.map((a) => a.getAttribute('href')));
					expect(found).toEqual(['/products/redmi-note-13-128', '/products/galaxy-a55-128', '/products/iphone-13-128']);
					await expect(page.locator('main select[name="sort"]')).toHaveValue('cheapest');
					await expect(page.locator('main input[name="q"]')).toHaveValue('128');
				}
				if (name === 'product') {
					await expect(page.locator('main .shop-gallery-photo')).toHaveCount(3);
					await expect(page.locator('main .shop-gallery-photo:visible')).toHaveCount(1);
					await expect(page.locator('main .shop-specs tr')).toHaveCount(5);
					await expect(page.locator('main .shop-grid .shop-card')).toHaveCount(4);
					await expect(page.locator('main form.lead input[name="phone"]')).toBeVisible();
				}
				if (mode === 'light' && name !== 'found') await expect(page).toHaveScreenshot(`shop-${name}-${width}.png`, { fullPage: true });
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${name}: axe`
				).toEqual([]);
				expect(external, `${name}: requests left the site`).toEqual([]);
				await context.close();
			}
		});

test('finding works as a plain form, and the gallery as plain links', async ({ browser }) => {
	const context = await browser.newContext({ viewport: { width: 360, height: 900 }, javaScriptEnabled: false, locale: 'fa-IR', timezoneId: 'Asia/Tehran' });
	const page = await context.newPage();
	await page.goto(`${origin}/products`);
	await page.locator('main input[name="q"]').fill('شارژر');
	await page.locator('main select[name="sort"]').selectOption('dearest');
	await page.locator('main .shop-find button[type="submit"]').click();
	await page.waitForURL((url) => url.searchParams.get('sort') === 'dearest');
	expect(new URL(page.url()).searchParams.get('q')).toBe('شارژر');
	await expect(page.locator('main .shop-grid .card-link')).toHaveCount(1);
	await expect(page.locator('main .shop-grid .card-link')).toHaveAttribute('href', '/products/charger-samsung-25w');
	// The address alone gives the same list: it can be shared.
	const shared = page.url();
	await page.goto(`${origin}/products`);
	await page.goto(shared);
	await expect(page.locator('main .shop-grid .card-link')).toHaveCount(1);
	// A small photo shows the large one of the same number.
	await page.goto(`${origin}${PRODUCT}`);
	await expect(page.locator('#photo-1')).toBeVisible();
	await page.locator('main .shop-thumbs a[href="#photo-2"]').click();
	await expect(page.locator('#photo-2')).toBeVisible();
	await expect(page.locator('#photo-1')).toBeHidden();
	await context.close();
});

/** Sets the theme; on a version conflict the server names the current version, so retry with it. */
async function setTheme(request: APIRequestContext, value: Record<string, unknown>) {
	let version = 0;
	for (let i = 0; i < 3; i++) {
		const res = await request.post(`${origin}/v1/commands/settings.update`, { data: { group: 'theme', value, version } });
		if (res.ok()) return;
		const body = await res.json();
		expect(res.status(), JSON.stringify(body)).toBe(409);
		version = body.current_version;
	}
	throw new Error('theme version kept changing');
}

test('on a phone the price and the way to buy are on the first screen of a product', async ({ browser }) => {
	const context = await browser.newContext({ viewport: { width: 360, height: 780 }, locale: 'fa-IR', timezoneId: 'Asia/Tehran', reducedMotion: 'reduce' });
	const page = await context.newPage();
	await open(page, PRODUCT);
	for (const part of [page.locator('.product-buy .price'), page.locator('.product-buy .shop-state'), page.locator('.product-buy a[href="#request"]')]) {
		const box = (await part.boundingBox())!;
		expect(box.y + box.height).toBeLessThanOrEqual(780);
	}
	await context.close();
});

test('the product strip scrolls by keyboard and has a name', async ({ browser }) => {
	const context = await browser.newContext({ viewport: { width: 360, height: 900 }, locale: 'fa-IR', timezoneId: 'Asia/Tehran', reducedMotion: 'reduce' });
	const api = context.request;
	const login = await api.post(`${origin}/v1/auth/login`, { data: addAdmin('shop') });
	expect(login.status(), 'the run-time admin signs in').toBe(204);
	const strip = (id: string, props: Record<string, unknown>) => ({ blocks: [{ id, type: 'shop_products', variant: 'strip', props }] });
	const made = await api.post(`${origin}/v1/entities/page`, {
		data: { data: { slug: 'strip', title: 'ردیف کالا', published: true, doc: { sections: [{ blocks: [{ id: 'top', type: 'text', props: { markdown: '# ردیف کالا' } }] }, strip('named', { title: 'تازه‌ها', limit: 8 }), strip('bare', { limit: 8 })] } } }
	});
	expect(made.ok(), await made.text()).toBe(true);
	const page = await context.newPage();
	await page.goto(`${origin}/strip`);
	// Named by its heading, or by the shop's own word.
	await expect(page.getByRole('list', { name: 'تازه‌ها' })).toHaveCount(1);
	await expect(page.getByRole('list', { name: 'محصولات' })).toHaveCount(1);
	for (const id of ['named', 'bare']) {
		const list = id === 'named' ? page.getByRole('list', { name: 'تازه‌ها' }) : page.getByRole('list', { name: 'محصولات' });
		await expect(list).toBeVisible();
		await list.focus();
		await expect(list).toBeFocused();
		const before = await list.evaluate((e) => e.scrollLeft);
		await page.keyboard.press('ArrowLeft');
		await expect.poll(() => list.evaluate((e) => e.scrollLeft), `${id}: the arrow key scrolls the row`).not.toBe(before);
	}
	const axe = await new AxeBuilder({ page }).analyze();
	expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`)).toEqual([]);
	await context.close();
});

test('every look draws the cards as an even grid', async ({ browser }) => {
	test.setTimeout(150_000);
	const context = await browser.newContext({ locale: 'fa-IR', timezoneId: 'Asia/Tehran', reducedMotion: 'reduce' });
	const api = context.request;
	const admin = addAdmin('shop');
	const login = await api.post(`${origin}/v1/auth/login`, { data: admin });
	expect(login.status(), 'the run-time admin signs in').toBe(204);
	const theme = (await (await api.get(`${origin}/v1/settings/theme`)).json()).value as Record<string, unknown>;
	const page = await context.newPage();
	const problems: string[] = [];
	try {
		for (const look of LOOKS) {
			await setTheme(api, { ...theme, look });
			for (const [mode, width] of [['light', 1280], ['dark', 360]] as const) {
				await page.emulateMedia({ colorScheme: mode, reducedMotion: 'reduce' });
				await page.setViewportSize({ width, height: 900 });
				await page.goto(`${origin}/products`);
				await page.evaluate(() => document.fonts.ready);
				const g = await grid(page);
				const at = `${look} ${mode} ${width}`;
				if (g.cards !== 10) problems.push(`${at}: ${g.cards} cards`);
				if (g.perRow !== (width === 360 ? 2 : 4)) problems.push(`${at}: ${g.perRow} cards in a row`);
				if (g.widths.length !== 1) problems.push(`${at}: card widths ${g.widths.join(', ')}`);
				const wide = await page.evaluate(() => document.documentElement.scrollWidth);
				if (wide > width) problems.push(`${at}: page is ${wide} px wide`);
				// A card is a visible thing in every look: a border, a shadow or a surface of its own.
				const drawn = await page.locator('main .shop-grid > .shop-card').first().evaluate((el) => {
					const s = getComputedStyle(el);
					const page = getComputedStyle(document.body).backgroundColor;
					const border = ['Top', 'Bottom'].some((side) => parseFloat(s.getPropertyValue(`border-${side.toLowerCase()}-width`)) > 0);
					return border || s.boxShadow !== 'none' || s.backgroundColor !== page;
				});
				if (!drawn) problems.push(`${at}: the card has no border, shadow or surface`);
				const axe = await new AxeBuilder({ page }).analyze();
				for (const v of axe.violations) problems.push(`${at}: ${v.id} (${v.nodes.length} elements)`);
			}
		}
	} finally {
		await setTheme(api, theme);
	}
	expect(problems, 'layout and accessibility problems').toEqual([]);
	await context.close();
});

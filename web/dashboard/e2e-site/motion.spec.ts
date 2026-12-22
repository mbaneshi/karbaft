import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };
import { addAdmin } from './user.mjs';

/**
 * Motion as data (UI primitives stage 6a, #670, ADR 0046) in a real engine:
 * the page of `crates/server/tests/motion.rs` (an entrance of each step and
 * both hovers, top-level and nested) under two brands whose motion choices
 * differ (`karbaft` «ملایم», 2px; `light-accent` «پرجنب‌وجوش», 6px). Under
 * reduced motion nothing runs; with motion an entrance plays on scroll and
 * ends visible; a lift moves by the site's distance. No screenshot baseline
 * (decision M10): a still of a motion page proves nothing.
 *
 * The page is created through the API, as layout.spec.ts creates its own,
 * by an admin user this spec adds with a password made at run time.
 *
 * The theme's moving drawings are outside this spec's reach: reduced motion
 * reaches an SVG inside `<img>` only with Chromium's forced flag
 * (`--force-prefers-reduced-motion`), not with DevTools media emulation.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'light-accent'] as const;
const DISTANCE: Record<(typeof BRANDS)[number], number> = { karbaft: 2, 'light-accent': 6 };
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

type Node = { id: string; type: string; props: Record<string, unknown>; style?: Record<string, string>; children?: Node[] };
const leaf = (id: string, type: string, props: Record<string, unknown>, style?: Record<string, string>): Node =>
	style ? { id, type, props, style } : { id, type, props };
const words = 'یک بند نمونه که صفحه را بلند می‌کند تا روی گوشی بشود آن را پیمود. '.repeat(6);
const text = (id: string, style?: Record<string, string>) => leaf(id, 'text', { markdown: words }, style);

/** The same five sections as `motion.rs: fixture_page(true)`. */
const sections = [
	leaf('m-hero', 'hero', { title: 'حرکت به اندازهٔ سایت', subtitle: 'ورود و نشانگر، به اندازهٔ گام‌های سایت' }, { enter: 'rise' }),
	leaf(
		'm-cards',
		'cards',
		{
			title: 'سه کارت',
			items: [
				{ title: 'یک', body: 'کارت نخست.' },
				{ title: 'دو', body: 'کارت دوم.' },
				{ title: 'سه', body: 'کارت سوم.' }
			]
		},
		{ hover: 'lift' }
	),
	text('m-still'),
	{
		id: 'm-box',
		type: 'box',
		props: {},
		style: { hover: 'glow' },
		children: [
			leaf('m-heading', 'heading', { text: 'تیتری که پیدا می‌شود', level: 2 }, { enter: 'fade' }),
			leaf('m-image', 'image', { image_src: '/static/samples/room.svg', image_alt: 'نمای اتاق' }, { enter: 'zoom' })
		]
	},
	{
		id: 'm-stack',
		type: 'stack',
		props: {},
		children: [text('m-text-1', { enter: 'rise' }), text('m-text-2', { enter: 'rise' }), text('m-text-3', { enter: 'rise' })]
	}
].map((b) => ({ blocks: [b] }));

const ENTERING: Record<string, string> = {
	'm-hero': 'karb-enter-rise',
	'm-heading': 'karb-enter-fade',
	'm-image': 'karb-enter-zoom',
	'm-text-1': 'karb-enter-rise',
	'm-text-2': 'karb-enter-rise',
	'm-text-3': 'karb-enter-rise'
};

async function ensureMotionPage(request: APIRequestContext, id: string) {
	const site = origin(id);
	if ((await request.get(`${site}/motion`)).status() === 200) return;
	const { username, password } = addAdmin(id);
	const login = await request.post(`${site}/v1/auth/login`, { data: { username, password } });
	expect(login.status()).toBe(204);
	const res = await request.post(`${site}/v1/entities/page`, {
		data: { data: { slug: 'motion', title: 'حرکت', published: true, doc: { sections } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensureMotionPage(request, id);
		await request.dispose();
	}
});

async function openPage(
	browser: Browser,
	id: string,
	path: string,
	o: { width: number; reducedMotion: 'reduce' | 'no-preference'; colorScheme?: 'light' | 'dark' }
): Promise<{ page: Page; external: string[]; close: () => Promise<void> }> {
	const context = await browser.newContext({
		viewport: { width: o.width, height: 900 },
		colorScheme: o.colorScheme ?? 'light',
		reducedMotion: o.reducedMotion,
		locale: 'fa-IR',
		timezoneId: 'Asia/Tehran'
	});
	const page = await context.newPage();
	const external: string[] = [];
	await page.route(
		(url) => url.origin !== origin(id),
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	await page.goto(`${origin(id)}${path}`);
	await page.evaluate(() => document.fonts.ready);
	return { page, external, close: () => context.close() };
}

/** Scrolls to the end of the page in steps of half a screen. */
async function scrollThrough(page: Page) {
	const end = await page.evaluate(() => document.documentElement.scrollHeight);
	for (let y = 0; y <= end; y += 450) {
		await page.evaluate((top) => window.scrollTo(0, top), y);
		await page.waitForTimeout(30);
	}
}

const computed = (page: Page, id: string, prop: string) =>
	page.locator(`#${id}`).evaluate((e, p) => getComputedStyle(e).getPropertyValue(p), prop);

/** The vertical offset of a computed transform (`none` is 0). */
const offsetY = (transform: string) => (transform === 'none' ? 0 : Number(transform.replace(/^matrix\(|\)$/g, '').split(',')[5]));

test('under reduced motion no animation runs', async ({ browser }) => {
	for (const id of BRANDS)
		for (const width of [360, 1280]) {
			for (const path of ['/motion', '/']) {
				const { page, close } = await openPage(browser, id, path, { width, reducedMotion: 'reduce' });
				await scrollThrough(page);
				expect(await page.evaluate(() => document.getAnimations().length), `${id} ${width} ${path}: animations`).toBe(0);
				await close();
			}
			const { page, close } = await openPage(browser, id, '/motion', { width, reducedMotion: 'reduce' });
			for (const block of Object.keys(ENTERING)) {
				expect(await computed(page, block, 'animation-name'), `${id} ${width} ${block}`).toBe('none');
				expect(await computed(page, block, 'opacity'), `${id} ${width} ${block}`).toBe('1');
			}
			await page.locator('#m-cards').scrollIntoViewIfNeeded();
			await page.locator('#m-cards').hover();
			await page.waitForTimeout(400);
			expect(await computed(page, 'm-cards', 'transform'), `${id} ${width}: no lift`).toBe('none');
			await close();
		}
});

test('with motion an entrance plays on scroll and ends visible', async ({ browser }) => {
	for (const id of BRANDS) {
		const { page, close } = await openPage(browser, id, '/motion', { width: 360, reducedMotion: 'no-preference' });
		expect(await computed(page, 'm-hero', 'animation-name')).toBe('karb-enter-rise');
		expect(await computed(page, 'm-hero', 'animation-timeline')).toContain('view');
		for (const [block, name] of Object.entries(ENTERING)) {
			expect(await computed(page, block, 'animation-name'), `${id} ${block}`).toBe(name);
			await page.locator(`#${block}`).evaluate((e) => e.scrollIntoView({ block: 'center' }));
			await expect.poll(() => computed(page, block, 'opacity'), { message: `${id} ${block} ends visible` }).toBe('1');
		}
		// A block below the fold has not entered yet when the page opens.
		await page.evaluate(() => window.scrollTo(0, 0));
		await expect.poll(() => computed(page, 'm-text-3', 'opacity').then(Number)).toBeLessThan(1);
		await close();
	}
});

test("hover lifts by the site's distance", async ({ browser }) => {
	for (const id of BRANDS) {
		const { page, close } = await openPage(browser, id, '/motion', { width: 1280, reducedMotion: 'no-preference' });
		const cards = page.locator('#m-cards');
		await cards.scrollIntoViewIfNeeded();
		expect(offsetY(await computed(page, 'm-cards', 'transform'))).toBe(0);
		await cards.hover();
		await expect.poll(async () => offsetY(await computed(page, 'm-cards', 'transform')), { message: `${id}: lift` }).toBe(-DISTANCE[id]);
		const box = page.locator('#m-box');
		await box.scrollIntoViewIfNeeded();
		await box.hover({ position: { x: 4, y: 4 } });
		await expect.poll(() => computed(page, 'm-box', 'box-shadow'), { message: `${id}: glow` }).toContain('2px');
		await close();
	}
});

for (const mode of ['light', 'dark'] as const)
	test(`the motion page in RTL at 360 and 1280: ${mode}`, async ({ browser }) => {
		for (const id of BRANDS)
			for (const width of [360, 1280]) {
				const { page, external, close } = await openPage(browser, id, '/motion', { width, reducedMotion: 'no-preference', colorScheme: mode });
				await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {})))));
				expect(await page.evaluate(() => document.documentElement.dir), `${id}: direction`).toBe('rtl');
				await scrollThrough(page);
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, `${id} ${width}: no sideways scroll`).toBeLessThanOrEqual(inner);
				// Every entering block in view, so axe reads each at its end state.
				for (const block of Object.keys(ENTERING)) {
					await page.locator(`#${block}`).evaluate((e) => e.scrollIntoView({ block: 'center' }));
					await expect.poll(() => computed(page, block, 'opacity')).toBe('1');
				}
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id} ${width}: axe`
				).toEqual([]);
				expect(external, `${id}: requests left the site`).toEqual([]);
				await close();
			}
	});

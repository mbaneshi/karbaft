import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * FD-27 conformance for the full-width section (UI primitives, gap G1,
 * #670, ADR 0670). Two pages with the same sections: `full-width`, whose
 * second section is `width: full` and holds a box with a backdrop and a
 * text beside it, and `full-width-off`, the same without the step. Under
 * the three brands × light/dark × 360/1280 px: right to left, no sideways
 * scroll, the box touches both edges of the screen, its content and the
 * text beside it stay on the lines of the page's measure, every other
 * section (plain, narrow, band) is exactly as wide as without the step,
 * axe clean, nothing loaded from another host. Baselines on one brand:
 * the full page at light/dark × 360/1280, and the page without the step at
 * light 1280, so the two can be put side by side.
 *
 * The pages are created through the API, as layout.spec.ts creates its
 * own, with the admin user serve.mjs makes for every brand's site.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;
const BACKDROP = '/static/samples/room.svg';

const leaf = (id: string, type: string, props: Record<string, unknown>) => ({ id, type, props });
const text = (id: string, markdown: string) => leaf(id, 'text', { markdown });

const sections = (full: boolean) => [
	{ blocks: [text('plain-text', 'یک بخش معمولی: این متن روی پهنای صفحه می‌ماند و خط‌های آن اندازهٔ خواندن را نشان می‌دهد.')] },
	{
		...(full ? { width: 'full' } : {}),
		blocks: [
			{
				id: 'wide-box',
				type: 'box',
				props: { backdrop: BACKDROP },
				style: { surface: 'inverse', scrim: 'strong', height: 'half', pad: 'l', justify: 'center', align: 'start' },
				children: [
					leaf('wide-title', 'heading', { text: 'تصویری که از لبه تا لبه می‌رود', level: 1 }),
					text('wide-text', 'متن درون کادر روی همان خط‌های متن صفحه می‌ماند و خوانا است.'),
					leaf('wide-cta', 'button', { label: 'گفت‌وگو با ما', href: '/contact', kind: 'primary' })
				]
			},
			text('beside-text', 'این متن در همان بخش است و روی پهنای صفحه مانده است.')
		]
	},
	{ width: 'narrow', blocks: [text('narrow-text', 'یک بخش باریک، برای خواندن، در همان صفحه.')] },
	{ band: 'muted', blocks: [text('band-text', 'یک بخش با رنگ زمینه که مثل پیش تا لبه‌ها رنگ می‌گیرد.')] }
];

async function ensurePages(request: APIRequestContext, site: string) {
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	for (const [slug, full] of [
		['full-width', true],
		['full-width-off', false]
	] as const) {
		if ((await request.get(`${site}/${slug}`)).status() === 200) continue;
		const res = await request.post(`${site}/v1/entities/page`, {
			data: { data: { slug, title: 'بخش تمام‌پهنا', published: true, doc: { sections: sections(full) } } }
		});
		expect(res.ok(), await res.text()).toBe(true);
	}
}

/** Opens a page of a brand's site offline and waits for its fonts, images and backdrop. */
async function show(page: Page, id: string, slug: string, external: string[]) {
	await page.route(
		(url) => url.origin !== origin(id),
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	const res = await page.goto(`${origin(id)}/${slug}`);
	expect(res?.status(), `${id}/${slug}: status`).toBe(200);
	await page.evaluate(() => document.fonts.ready);
	await page.evaluate((src) => {
		const backdrop = new Image();
		backdrop.src = src;
		return Promise.all([backdrop, ...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {}))));
	}, BACKDROP);
}

type Edges = { left: number; right: number };
const IDS = ['plain-text', 'wide-box', 'wide-title', 'wide-text', 'beside-text', 'narrow-text', 'band-text'] as const;
const edges = (page: Page) =>
	page.evaluate((ids) => {
		const out: Record<string, Edges> = {};
		for (const id of ids) {
			const r = document.getElementById(id)!.getBoundingClientRect();
			out[id] = { left: r.left, right: r.right };
		}
		return out;
	}, IDS as unknown as string[]);
const sideways = (page: Page) => page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth] as const);
/** Two boxes share their inline edges, to half a pixel. */
function same(a: Edges, b: Edges, what: string) {
	expect(Math.abs(a.left - b.left), `${what}: left edge ${a.left} against ${b.left}`).toBeLessThanOrEqual(0.5);
	expect(Math.abs(a.right - b.right), `${what}: right edge ${a.right} against ${b.right}`).toBeLessThanOrEqual(0.5);
}
/** A box starts on the measure's starting line (the right one, the page is right to left) and ends inside it. */
function onTheLines(a: Edges, measure: Edges, what: string) {
	expect(Math.abs(a.right - measure.right), `${what}: starting edge ${a.right} against ${measure.right}`).toBeLessThanOrEqual(0.5);
	expect(a.left, `${what}: ends inside the measure`).toBeGreaterThanOrEqual(measure.left - 0.5);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensurePages(request, origin(id));
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`a full-width section in RTL: ${mode}, ${width} px`, async ({ browser }) => {
			for (const id of BRANDS) {
				const context = await browser.newContext({
					viewport: { width, height: 900 },
					colorScheme: mode,
					reducedMotion: 'reduce',
					locale: 'fa-IR',
					timezoneId: 'Asia/Tehran'
				});
				const external: string[] = [];

				// Without the step: the box stops at the page's measure.
				const off = await context.newPage();
				await show(off, id, 'full-width-off', external);
				const before = await edges(off);
				const [offScroll, offInner] = await sideways(off);
				expect(offScroll, `${id}: no sideways scroll without the step`).toBeLessThanOrEqual(offInner);
				same(before['wide-box'], before['plain-text'], `${id}: without the step the box is as wide as the measure`);
				expect(before['wide-box'].left, `${id}: without the step the box stops short of the screen's edge`).toBeGreaterThan(1);
				if (id === 'karbaft' && mode === 'light' && width === 1280)
					await expect(off).toHaveScreenshot('full-width-off-light-1280.png', { fullPage: true });
				await off.close();

				// With the step.
				const page = await context.newPage();
				await show(page, id, 'full-width', external);
				expect(await page.evaluate(() => document.documentElement.dir), `${id}: direction`).toBe('rtl');
				const [scroll, inner] = await sideways(page);
				expect(scroll, `${id}: no sideways scroll`).toBeLessThanOrEqual(inner);
				const now = await edges(page);
				same(now['wide-box'], { left: 0, right: inner }, `${id}: the box touches both edges of the screen`);
				// What the box holds, and the text beside it, sit on the page's lines.
				for (const inside of ['wide-title', 'wide-text'] as const)
					onTheLines(now[inside], now['plain-text'], `${id}: ${inside} keeps the page's measure`);
				same(now['beside-text'], now['plain-text'], `${id}: the text beside the box keeps the page's measure`);
				// Every other section is exactly where it was without the step.
				for (const other of ['plain-text', 'narrow-text', 'band-text', 'beside-text'] as const)
					same(now[other], before[other], `${id}: ${other} is where it was`);
				if (width === 360) expect(now['plain-text'].left, `${id}: text keeps an inset on a phone`).toBeGreaterThanOrEqual(8);
				if (id === 'karbaft') await expect(page).toHaveScreenshot(`full-width-${mode}-${width}.png`, { fullPage: true });
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
		});

for (const width of [360, 1280])
	test(`a visible scrollbar cannot push a full-width page sideways: ${width} px`, async ({ browser }) => {
		// A classic scrollbar makes the page's box narrower than the screen. The
		// rules read the page's own box, never a viewport unit, so the box in the
		// full section follows it. The inset below stands in for the scrollbar.
		const context = await browser.newContext({ viewport: { width, height: 900 }, locale: 'fa-IR', timezoneId: 'Asia/Tehran' });
		const page = await context.newPage();
		await show(page, 'karbaft', 'full-width', []);
		await page.addStyleTag({ content: 'html{padding-inline-end:17px}' });
		const [scroll, inner] = await sideways(page);
		expect(scroll, 'no sideways scroll').toBeLessThanOrEqual(inner);
		const now = await edges(page);
		same(now['wide-box'], { left: 17, right: inner }, 'the box follows the page, not the screen');
		await context.close();
	});

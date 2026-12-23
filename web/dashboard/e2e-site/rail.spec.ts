import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * The rail (UI primitives package 4-4, #670): one row of blocks scrolled
 * sideways with the start of the next one in view, contained or bleeding to
 * the screen's edges. The page is never wider than the screen, the row
 * starts at the inline start (right to left), and the keyboard scrolls it.
 */
const SITES = brands as unknown as Record<string, { port: number }>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

const tile = (i: number) => ({
	id: `tile-${i}`,
	type: 'box',
	variant: 'card',
	props: {},
	style: {},
	children: [{ id: `tile-text-${i}`, type: 'paragraph', props: { text: `نمونهٔ کار ${i.toLocaleString('fa-IR')}` } }]
});
const rail = (id: string, label: string, edge: string | null) => ({
	id,
	type: 'rail',
	props: edge ? { label, edge } : { label },
	style: { columns: { base: '1', tablet: '3' } },
	children: [1, 2, 3, 4, 5, 6].map((i) => ({ ...tile(i), id: `${id}-${i}`, children: [{ ...tile(i).children[0], id: `${id}-t${i}` }] }))
});
const sections = [
	{ blocks: [{ id: 'top', type: 'heading', props: { text: 'دیوار نمونه‌ها', level: 1 } }, rail('inside', 'کارهای اخیر', null)] },
	{ blocks: [rail('wide', 'سالن در تصویر', 'bleed')] }
];

async function ensureRailPage(request: APIRequestContext, site: string) {
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	if ((await request.get(`${site}/rail`)).status() === 200) return;
	const res = await request.post(`${site}/v1/entities/page`, {
		data: { data: { slug: 'rail', title: 'ردیف', published: true, doc: { sections } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensureRailPage(request, origin(id));
		await request.dispose();
	}
});

async function open(browser: Browser, id: string, width: number, mode: 'light' | 'dark' = 'light') {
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
		(url) => url.origin !== origin(id),
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	await page.goto(`${origin(id)}/rail`);
	await page.evaluate(() => document.fonts.ready);
	return { page, context, external };
}

const box = async (page: Page, selector: string) => (await page.locator(selector).boundingBox())!;
/** The screen without a scrollbar. */
const screen = (page: Page) => page.evaluate(() => document.documentElement.clientWidth);
const noWider = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth);

for (const width of [360, 1280])
	test(`at ${width}: the rail scrolls inside itself, starts at the right and cuts the next tile`, async ({ browser }) => {
		const { page, context, external } = await open(browser, 'karbaft', width);
		expect(await noWider(page)).toBe(true);
		for (const id of ['inside', 'wide']) {
			const row = await box(page, `#${id}`);
			const first = await box(page, `#${id}-1`);
			const second = await box(page, `#${id}-2`);
			expect(await page.locator(`#${id}`).evaluate((e) => e.scrollWidth > e.clientWidth)).toBe(true);
			// Right to left: the first tile is at the inline start.
			expect(first.x + first.width).toBeGreaterThan(second.x + second.width);
			// Some tile is cut by the row's far edge: there is visibly more.
			const tiles = await Promise.all([1, 2, 3, 4, 5, 6].map((i) => box(page, `#${id}-${i}`)));
			expect(tiles.some((t) => t.x < row.x && t.x + t.width > row.x)).toBe(true);
		}
		// The bleeding row reaches both edges; its first tile starts where the
		// page's own content does.
		const wide = await box(page, '#wide');
		expect(wide.x).toBeCloseTo(0, 0);
		expect(wide.width).toBeCloseTo(await screen(page), 0);
		const top = await box(page, '#top');
		const first = await box(page, '#wide-1');
		expect(first.x + first.width).toBeCloseTo(top.x + top.width, 0);
		const inside = await box(page, '#inside');
		expect(inside.x + inside.width).toBeCloseTo(top.x + top.width, 0);
		expect(external).toEqual([]);
		await context.close();
	});

test('the keyboard reaches each rail by name and scrolls it', async ({ browser }) => {
	const { page, context } = await open(browser, 'karbaft', 360);
	const row = page.getByRole('region', { name: 'کارهای اخیر' });
	await row.focus();
	const before = await row.evaluate((e) => e.scrollLeft);
	await page.keyboard.press('ArrowLeft');
	await expect.poll(() => row.evaluate((e) => e.scrollLeft)).toBeLessThan(before);
	await expect(page.getByRole('region', { name: 'سالن در تصویر' })).toHaveCount(1);
	await context.close();
});

for (const mode of ['light', 'dark'] as const)
	test(`axe and the accessibility tree under three brands: ${mode}`, async ({ browser }) => {
		const trees: Record<string, string> = {};
		for (const id of BRANDS) {
			const { page, context } = await open(browser, id, 360, mode);
			const axe = await new AxeBuilder({ page }).analyze();
			expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`), id).toEqual([]);
			expect(await noWider(page), id).toBe(true);
			trees[id] = await page.locator('main').ariaSnapshot();
			await context.close();
		}
		for (const id of BRANDS) expect(trees[id], id).toBe(trees.karbaft);
		for (const width of [360, 1280]) {
			const { page, context } = await open(browser, 'karbaft', width, mode);
			await expect(page).toHaveScreenshot(`rail-${mode}-${width}.png`, { fullPage: true });
			await context.close();
		}
	});

test('tiles that all fit have no arrows under them', async ({ browser, playwright }) => {
	const request = await playwright.request.newContext();
	await ensureRailPage(request, origin('karbaft'));
	const row = (id: string, tiles: number) => ({ ...rail(id, id, null), children: rail(id, id, null).children.slice(0, tiles) });
	const after = (id: string) => ({ id: `after-${id}`, type: 'paragraph', props: { text: 'پس از ردیف' } });
	if ((await request.get(`${origin('karbaft')}/rail-fit`)).status() !== 200) {
		const blocks = [row('one', 1), after('one'), row('three', 3), after('three'), row('six', 6), after('six')];
		const res = await request.post(`${origin('karbaft')}/v1/entities/page`, {
			data: { data: { slug: 'rail-fit', title: 'جا می‌شود', published: true, doc: { sections: [{ blocks }] } } }
		});
		expect(res.ok(), await res.text()).toBe(true);
	}
	await request.dispose();
	const { page, context } = await open(browser, 'karbaft', 1280);
	await page.goto(`${origin('karbaft')}/rail-fit`);
	const gap = async (id: string) => {
		const r = await box(page, `#${id}`);
		return (await box(page, `#after-${id}`)).y - (r.y + r.height);
	};
	// The arrows are a line of their own between a row and what follows it.
	expect(await gap('six')).toBeGreaterThan((await gap('three')) + 40);
	expect(await gap('one')).toBeCloseTo(await gap('three'), 0);
	await context.close();
});

test('inside a stack or a grid a rail has no arrows, and pushes nothing', async ({ browser, playwright }) => {
	const request = await playwright.request.newContext();
	await ensureRailPage(request, origin('karbaft'));
	const note = (id: string) => ({ id, type: 'paragraph', props: { text: 'کنار ردیف' } });
	if ((await request.get(`${origin('karbaft')}/rail-nested`)).status() !== 200) {
		const blocks = [
			{ id: 'grid', type: 'grid', props: {}, style: { columns: '2' }, children: [rail('in-grid', 'در شبکه', null), note('beside')] },
			{ id: 'stack', type: 'stack', props: {}, style: {}, children: [rail('in-stack', 'در ستون', null), note('below')] }
		];
		const res = await request.post(`${origin('karbaft')}/v1/entities/page`, {
			data: { data: { slug: 'rail-nested', title: 'تو در تو', published: true, doc: { sections: [{ blocks }] } } }
		});
		expect(res.ok(), await res.text()).toBe(true);
	}
	await request.dispose();
	const { page, context } = await open(browser, 'karbaft', 1280);
	await page.goto(`${origin('karbaft')}/rail-nested`);
	const beside = await box(page, '#beside');
	expect(beside.y).toBeCloseTo((await box(page, '#in-grid')).y, 0);
	const stack = await box(page, '#in-stack');
	expect((await box(page, '#below')).y - (stack.y + stack.height)).toBeLessThan(44);
	expect(await noWider(page)).toBe(true);
	await context.close();
});

test('the arrows are named for a screen reader', async ({ browser }) => {
	const { page, context } = await open(browser, 'karbaft', 1280);
	const tree = await (await context.newCDPSession(page)).send('Accessibility.getFullAXTree');
	const buttons = tree.nodes.filter((n) => n.role?.value === 'button').map((n) => n.name?.value);
	expect(buttons).toEqual(expect.arrayContaining(['قبلی', 'بعدی']));
	await context.close();
});

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * FD-27 conformance for the R2 block catalogue: one page holding every
 * page block type in every variant (each filled with its fixture, as the
 * server describes it), under the three brands × light/dark × 360/1280 px.
 * Evidence: a screenshot, axe clean, no sideways scroll, nothing loaded
 * from another host, and the same accessibility tree for every brand.
 * The page is created through the API from the server's own catalogue
 * (`x-blocks` on the page schema), so a new block or variant joins the
 * suite without editing this file.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

type Def = { type: string; group?: string; variants: { id: string }[]; fixtures: Record<string, unknown>[] };

/** Finds the page entity's block catalogue anywhere in the modules listing. */
function findBlocks(v: unknown): Def[] | undefined {
	if (!v || typeof v !== 'object') return undefined;
	const o = v as Record<string, unknown>;
	if (Array.isArray(o['x-blocks'])) return o['x-blocks'] as Def[];
	for (const x of Object.values(o)) {
		const found = findBlocks(x);
		if (found) return found;
	}
	return undefined;
}

/** Two services of the site's own: the `appointments_services` block draws nothing without rows. */
async function ensureServices(request: APIRequestContext, site: string) {
	const create = async (type: string, data: Record<string, unknown>) => {
		const res = await request.post(`${site}/v1/entities/${type}`, { data: { data } });
		expect(res.ok(), await res.text()).toBe(true);
		return (await res.json()).id as string;
	};
	const listed = await (await request.get(`${site}/v1/entities/service`)).json();
	if (listed.items?.length) return;
	const location = await create('location', { name: 'مطب' });
	await create('service', { name: 'معاینه و مشاوره', duration_min: 30, price_text: 'رایگان', location });
	await create('service', { name: 'جرم‌گیری', duration_min: 45, price_rial: 8_000_000, location });
}

async function ensureCatalogue(request: APIRequestContext, site: string) {
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	await ensureServices(request, site);
	const existing = await request.get(`${site}/catalogue`);
	if (existing.status() === 200) return;
	const defs = findBlocks(await (await request.get(`${site}/v1/modules`)).json());
	expect(defs?.length, 'the page schema lists the catalogue').toBeGreaterThan(10);
	// The layout primitives hold children, which fixtures cannot: layout.spec.ts covers them (B12).
	const sections = defs!.filter((d) => d.group !== 'layout').map((d, i) => ({
		// Alternate bands so every block is also seen on a coloured band.
		...(i % 3 === 1 ? { band: 'muted' } : i % 3 === 2 ? { band: 'brand' } : {}),
		blocks: d.variants.map((v) => ({ id: `${d.type.replaceAll('_', '-')}-${v.id}`, type: d.type, variant: v.id, props: d.fixtures[0] }))
	}));
	const res = await request.post(`${site}/v1/entities/page`, {
		data: { data: { slug: 'catalogue', title: 'بلوک‌ها', published: true, doc: { sections } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensureCatalogue(request, origin(id));
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`catalogue: ${mode}, ${width} px`, async ({ browser }) => {
			const trees: Record<string, string> = {};
			for (const id of BRANDS) {
				const context = await browser.newContext({
					viewport: { width, height: 900 },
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
				await page.goto(`${origin(id)}/catalogue`);
				await page.evaluate(() => document.fonts.ready);
				// Lazy images: load them all before the full-page screenshot.
				await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {})))));
				expect(await page.evaluate(() => document.documentElement.scrollWidth), `${id}: page width`).toBe(width);
				expect(await page.locator('h1').count(), `${id}: one h1 per hero variant`).toBe(3);
				await expect(page).toHaveScreenshot(`catalogue-${id}-${mode}-${width}.png`, { fullPage: true });
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				trees[id] = await page.locator('body').ariaSnapshot();
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
			for (const id of BRANDS) expect(trees[id], `${id}: accessibility tree`).toBe(trees.karbaft);
		});

test('FAQ opens by keyboard, the gallery strip scrolls by keyboard, actions are real links', async ({ page }) => {
	await page.goto(`${origin('karbaft')}/catalogue`);
	const summary = page.locator('.faq summary').first();
	await summary.focus();
	await page.keyboard.press('Enter');
	await expect(page.locator('.faq details').first()).toHaveAttribute('open', '');
	const strip = page.locator('.gallery-scroll');
	await strip.focus();
	const before = await strip.evaluate((e) => e.scrollLeft);
	await page.keyboard.press('ArrowLeft');
	await expect.poll(() => strip.evaluate((e) => e.scrollLeft)).not.toBe(before);
	await expect(page.locator('.actions .btn').first()).toHaveAttribute('href', /^tel:/);
});

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * Twins (UI primitives stage 5d, #670): eight blocks have a version 2 built
 * from the layout primitives with the block's own props. One page shows,
 * for every twin and variant, the template block beside its twin (a grid of
 * two columns from the tablet screen up; before and after one under the
 * other, because its twin is already eight levels deep with the page and
 * the section), each filled with the block's fixture as the server
 * describes it. Under the three brands × light/dark × 360/1280 px: right to
 * left, no sideways scroll, axe clean, nothing loaded from another host.
 * Screenshots for the brand `karbaft` only (four new baselines), for the
 * founder to compare the twins with their templates by eye; the content is
 * compared by code in crates/server/tests/twins.rs.
 *
 * The page is created through the API with the admin user serve.mjs makes
 * for every brand's site.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

type Def = { type: string; variants: { id: string }[]; fixtures: Record<string, unknown>[] };
type Shipped = { type: string; version: number; variants: string[] };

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

/** Sets a settings group; on a version conflict retries with the version the server names. */
async function setGroup(request: APIRequestContext, site: string, group: string, value: unknown) {
	let version = 0;
	for (let i = 0; i < 3; i++) {
		const res = await request.post(`${site}/v1/commands/settings.update`, { data: { group, value, version } });
		if (res.ok()) return;
		const body = await res.json();
		expect(res.status(), JSON.stringify(body)).toBe(409);
		version = body.current_version;
	}
	throw new Error(`${group} version kept changing`);
}

async function ensureTwinsPage(request: APIRequestContext, site: string) {
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	if ((await request.get(`${site}/twins`)).status() === 200) return;
	await setGroup(request, site, 'layout', { enabled: true });
	const shipped = (await (await request.get(`${site}/v1/compositions/shipped`)).json()) as Shipped[];
	expect(shipped.map((s) => s.type).sort()).toEqual(['actions', 'before_after', 'cards', 'hero', 'image_text', 'services', 'team', 'testimonials']);
	const defs = findBlocks(await (await request.get(`${site}/v1/modules`)).json())!;
	const sections = shipped.flatMap((s) => {
		const d = defs.find((x) => x.type === s.type)!;
		return s.variants.map((variant) => {
			const name = `${s.type.replaceAll('_', '-')}-${variant}`;
			const pair = [
				{ id: `t-${name}`, type: s.type, variant, props: d.fixtures[0] },
				{ id: `w-${name}`, type: s.type, variant, version: s.version, props: d.fixtures[0] }
			];
			if (s.type === 'before_after') return { blocks: pair };
			return { blocks: [{ id: `g-${name}`, type: 'grid', props: {}, style: { columns: { base: '1', tablet: '2' }, gap: 'l' }, children: pair }] };
		});
	});
	const res = await request.post(`${site}/v1/entities/page`, {
		data: { data: { slug: 'twins', title: 'دوقلوها', published: true, doc: { sections } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensureTwinsPage(request, origin(id));
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`each twin beside its template in RTL at 360 and 1280: ${mode}, ${width} px`, async ({ browser }) => {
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
				await page.goto(`${origin(id)}/twins`);
				await page.evaluate(() => document.fonts.ready);
				await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {})))));
				expect(await page.evaluate(() => document.documentElement.dir), `${id}: direction`).toBe('rtl');
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, `${id}: no sideways scroll`).toBeLessThanOrEqual(inner);
				// Eighteen variants, each a template beside its twin.
				const pairs = await page.evaluate(() =>
					[...document.querySelectorAll('main [id^="t-"]')].map((t) => [t.id, !!document.querySelector(`[id^="w-${t.id.slice(2)}-"]`)])
				);
				expect(pairs.length, `${id}: every variant`).toBe(18);
				expect(pairs.filter(([, twin]) => !twin), `${id}: each template has its twin`).toEqual([]);
				expect(await page.locator('main').innerText(), `${id}: no path left`).not.toContain('{{');
				if (id === 'karbaft') await expect(page).toHaveScreenshot(`twins-${mode}-${width}.png`, { fullPage: true });
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
		});

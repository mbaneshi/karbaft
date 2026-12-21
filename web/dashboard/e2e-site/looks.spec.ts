import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * Looks (theme engine, spec 2026-12-17): every look on the three conformance
 * brands, light and dark, phone and desktop. A look changes shape, depth,
 * border and pattern, never a colour, so axe (contrast included) must stay
 * clean, nothing may scroll sideways, and nothing may load from another host.
 * Runs on its own site (`looks`) because it changes the site's theme.
 */
type Site = { port: number; theme: Record<string, unknown> };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const LOOKS = ['soft', 'minimal', 'civic', 'editorial', 'bento', 'neo', 'nature', 'haft-rang', 'girih', 'orosi'] as const;
const origin = `http://127.0.0.1:${SITES.looks.port}`;

type Def = { type: string; variants: { id: string }[]; fixtures: Record<string, unknown>[] };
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

/** Sets the theme; on a version conflict the server names the current version, so retry once with it. */
async function setTheme(request: APIRequestContext, value: Record<string, unknown>) {
	let version = 0;
	for (let i = 0; i < 3; i++) {
		const res = await request.post(`${origin}/v1/commands/settings.update`, { data: { group: 'theme', value, version } });
		if (res.ok()) {
			version = (await res.json()).version;
			return;
		}
		const body = await res.json();
		expect(res.status(), JSON.stringify(body)).toBe(409);
		version = body.current_version;
	}
	throw new Error('theme version kept changing');
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	const request = await playwright.request.newContext();
	const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	if ((await request.get(`${origin}/catalogue`)).status() !== 200) {
		const defs = findBlocks(await (await request.get(`${origin}/v1/modules`)).json());
		const sections = defs!.map((d, i) => ({
			...(i % 3 === 1 ? { band: 'muted' } : i % 3 === 2 ? { band: 'brand' } : {}),
			blocks: d.variants.map((v) => ({ id: `${d.type.replaceAll('_', '-')}-${v.id}`, type: d.type, variant: v.id, props: d.fixtures[0] }))
		}));
		const res = await request.post(`${origin}/v1/entities/page`, { data: { data: { slug: 'catalogue', title: 'بلوک‌ها', published: true, doc: { sections } } } });
		expect(res.ok(), await res.text()).toBe(true);
	}
	await request.dispose();
});

/** One test per brand, every look inside it: the failures of all looks are reported together, not just the first. */
for (const brand of BRANDS)
	test(`all looks on ${brand}: contrast, width, no foreign requests`, async ({ browser }) => {
		// Every look × 4 modes/widths, each with a page load and an axe scan: well past the 30 s default on a busy CI runner.
		test.setTimeout(150_000);
		const context = await browser.newContext({ locale: 'fa-IR', timezoneId: 'Asia/Tehran', reducedMotion: 'reduce' });
		const api = context.request;
		expect((await api.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } })).status()).toBe(204);
		const page = await context.newPage();
		const external: string[] = [];
		await page.route(
			(url) => url.origin !== origin,
			(route) => {
				external.push(route.request().url());
				return route.abort();
			}
		);
		const problems: string[] = [];
		for (const look of LOOKS) {
			await setTheme(api, { ...SITES[brand].theme, look });
			for (const [mode, width] of [['light', 1280], ['dark', 360], ['light', 360], ['dark', 1280]] as const) {
				await page.emulateMedia({ colorScheme: mode, reducedMotion: 'reduce' });
				await page.setViewportSize({ width, height: 900 });
				await page.goto(`${origin}/catalogue`);
				await page.evaluate(() => document.fonts.ready);
				await expect(page.locator('html')).toHaveAttribute('data-look', look);
				const wide = await page.evaluate(() => document.documentElement.scrollWidth);
				if (wide !== width) problems.push(`${look} ${mode} ${width}: page is ${wide} px wide`);
				if (mode === 'light' && width === 1280) await expect(page).toHaveScreenshot(`look-${look}-${brand}.png`);
				const axe = await new AxeBuilder({ page }).analyze();
				for (const v of axe.violations) problems.push(`${look} ${mode} ${width}: ${v.id} (${v.nodes.length} elements)`);
			}
		}
		expect(problems, 'accessibility and layout problems').toEqual([]);
		expect(external, 'requests left the site').toEqual([]);
		await context.close();
	});

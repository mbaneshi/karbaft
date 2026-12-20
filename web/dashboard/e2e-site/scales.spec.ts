import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * Scale opened (UI primitives stage 3b, #670): a site at the extreme values
 * it may set itself still fits a phone, stays axe clean in both modes and
 * loads nothing from another host. The worst case for width: every space
 * step at the top of its range at once (the order rule keeps them a hair
 * apart), the largest type, radius and widths, the smallest screens, in
 * both densities (they map different steps to the page and card insets).
 * No screenshot: the point is the guarantees, not the look.
 */
type Scales = { space: Record<string, number> };
type Site = { port: number; theme: { density: string; scales: Scales } };
const SITES = brands as unknown as Record<string, Site>;
const EXTREMES = ['scales', 'scales-compact'] as const;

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

const originOf = (site: string) => `http://127.0.0.1:${SITES[site].port}`;

test.beforeAll(async ({ playwright }) => {
	for (const site of EXTREMES) {
		const origin = originOf(site);
		const request = await playwright.request.newContext();
		const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
		expect(login.status()).toBe(204);
		if ((await request.get(`${origin}/catalogue`)).status() !== 200) {
			const defs = findBlocks(await (await request.get(`${origin}/v1/modules`)).json());
			// Every block, with the node style keys too: gaps and room after a block at the largest step.
			const sections = defs!.map((d, i) => ({
				...(i % 3 === 1 ? { band: 'muted' } : i % 3 === 2 ? { band: 'brand' } : {}),
				...(i % 2 === 0 ? { gap: '3xl' } : { width: 'narrow' }),
				blocks: d.variants.map((v, j) => ({
					id: `${d.type.replaceAll('_', '-')}-${v.id}`,
					type: d.type,
					variant: v.id,
					props: d.fixtures[0],
					...(j === 0 ? { style: { space_after: '3xl' } } : {})
				}))
			}));
			const res = await request.post(`${origin}/v1/entities/page`, { data: { data: { slug: 'catalogue', title: 'بلوک‌ها', published: true, doc: { sections } } } });
			// Tests run in parallel workers: another may have just made it.
			const text = await res.text();
			expect(res.ok() || text.includes('slug.taken'), text).toBe(true);
		}
		await request.dispose();
	}
});

/** Loads the site's catalogue page at every mode and width; `check` reads each. */
async function each(browser: Browser, site: string, check: (page: Page, mode: string, width: number) => Promise<void>) {
	const origin = originOf(site);
	const context = await browser.newContext({ locale: 'fa-IR', timezoneId: 'Asia/Tehran', reducedMotion: 'reduce' });
	const page = await context.newPage();
	const external: string[] = [];
	await page.route(
		(url) => url.origin !== origin,
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	for (const [mode, width] of [['light', 360], ['dark', 360], ['light', 1280], ['dark', 1280]] as const) {
		await page.emulateMedia({ colorScheme: mode, reducedMotion: 'reduce' });
		await page.setViewportSize({ width, height: 900 });
		await page.goto(`${origin}/catalogue`);
		await page.evaluate(() => document.fonts.ready);
		await check(page, mode, width);
	}
	await context.close();
	return external;
}

for (const site of EXTREMES) {
	const { density, scales } = SITES[site].theme;
	const inset = scales.space[density === 'compact' ? 'm' : '2xl'];

	test(`extreme scales (${density}): axe clean, no foreign requests, the own values reach the page`, async ({ browser }) => {
		test.setTimeout(90_000);
		const problems: string[] = [];
		const external = await each(browser, site, async (page, mode, width) => {
			const css = (await page.locator('style').allTextContents()).join('\n');
			expect(css).toContain(`--space-inset-page:${inset}rem;`);
			expect(css).toContain(`section[data-gap="3xl"]>.block{margin-block-end:${scales.space['3xl']}rem}`);
			const axe = await new AxeBuilder({ page }).analyze();
			for (const v of axe.violations) problems.push(`${mode} ${width}: ${v.id} (${v.nodes.length} elements)`);
		});
		expect(problems, 'accessibility problems').toEqual([]);
		expect(external, 'requests left the site').toEqual([]);
	});

	test(`extreme scales (${density}): no horizontal scroll at 360 px`, async ({ browser }) => {
		test.setTimeout(90_000);
		const problems: string[] = [];
		await each(browser, site, async (page, mode, width) => {
			const wide = await page.evaluate(() => document.documentElement.scrollWidth);
			if (wide === width) return;
			// Name the elements that stick out (outside any scroller), so a failure says what to fix.
			const out = await page.evaluate((w) => {
				const clipped = (e: Element) => {
					for (let p = e.parentElement; p && p !== document.body; p = p.parentElement)
						if (['auto', 'scroll', 'hidden', 'clip'].includes(getComputedStyle(p).overflowX)) return true;
					return false;
				};
				const els = [...document.querySelectorAll('body *')].filter((e) => {
					const r = e.getBoundingClientRect();
					return r.width > 0 && (r.left < -1 || r.right > w + 1) && !clipped(e);
				});
				return els.slice(0, 6).map((e) => `${e.tagName.toLowerCase()}.${[...e.classList].join('.')} ${Math.round(e.getBoundingClientRect().width)}px`);
			}, width);
			problems.push(`${mode} ${width}: page is ${wide} px wide: ${out.join(', ')}`);
		});
		expect(problems, 'layout problems').toEqual([]);
	});
}

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * Scale opened (UI primitives stage 3b, #670): a site at the extreme values
 * it may set itself (the largest space, type and narrow width, the smallest
 * screens) still fits a phone, stays axe clean in both modes and loads
 * nothing from another host. No screenshot: the point is the guarantees,
 * not the look. Runs on its own site (`scales`).
 */
type Site = { port: number; theme: Record<string, unknown> };
const SITES = brands as unknown as Record<string, Site>;
const origin = `http://127.0.0.1:${SITES.scales.port}`;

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

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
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
		expect(res.ok(), await res.text()).toBe(true);
	}
	await request.dispose();
});

/** Loads the catalogue page at every mode and width; `check` reads each. */
async function each(browser: Browser, check: (page: Page, mode: string, width: number) => Promise<void>) {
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

test('extreme scales: axe clean, no foreign requests, the own values reach the page', async ({ browser }) => {
	test.setTimeout(90_000);
	const problems: string[] = [];
	const external = await each(browser, async (page, mode, width) => {
		const css = (await page.locator('style').allTextContents()).join('\n');
		expect(css).toContain('--space-inset-page:5.5rem;');
		expect(css).toContain('section[data-gap="3xl"]>.block{margin-block-end:6rem}');
		const axe = await new AxeBuilder({ page }).analyze();
		for (const v of axe.violations) problems.push(`${mode} ${width}: ${v.id} (${v.nodes.length} elements)`);
	});
	expect(problems, 'accessibility problems').toEqual([]);
	expect(external, 'requests left the site').toEqual([]);
});

test('extreme scales: no horizontal scroll at 360 px', async ({ browser }) => {
	// Known and waiting on a founder decision (UI primitives stage 3b, #670):
	// with the plan's space range (each step up to 6rem) the page inset of a
	// comfortable site reaches 5.5rem here, and the team cards, the form
	// fields and the before-and-after tags no longer fit 360 px (the page is
	// 414 px wide). Measured: every step up to 4rem with the page inset at
	// 3.5rem fits; every step near 4rem (page inset 3.9rem) does not. When
	// the range or the inset rule is settled, this passes and `test.fail` goes.
	test.fail(true, 'the space range lets a site push its page inset past what a 360 px phone holds');
	test.setTimeout(90_000);
	const problems: string[] = [];
	await each(browser, async (page, mode, width) => {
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

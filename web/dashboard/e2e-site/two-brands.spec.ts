import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };
import { queueThemeDraft } from './db.mjs';

/**
 * FD-27 conformance, first run "two brands, one page": the professional
 * pack's home page (hero, text, cards and the lead form) under three
 * deliberately different brands × light/dark × 360/1280 px × motion
 * none/full. Evidence per combination: a screenshot, axe clean, and the
 * accessibility tree identical across brands; then a keyboard walk through
 * the lead form that must give the same stops, the same announced error and
 * the same result for every brand. Last, the publish flow: a draft brand
 * colour shows in the preview only, then on the live site once approved.
 */

type Site = { port: number; theme: Record<string, unknown> };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

/** Fails the test on any request that leaves the site. */
async function offline(page: Page, site: string) {
	const external: string[] = [];
	await page.route(
		(url) => url.origin !== site,
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	return external;
}

async function openHome(
	browser: Browser,
	id: string,
	opts: { mode: 'light' | 'dark'; width: number; motion: 'none' | 'full' }
) {
	const context = await browser.newContext({
		viewport: { width: opts.width, height: 900 },
		colorScheme: opts.mode,
		reducedMotion: opts.motion === 'none' ? 'reduce' : 'no-preference',
		locale: 'fa-IR',
		timezoneId: 'Asia/Tehran'
	});
	const page = await context.newPage();
	const external = await offline(page, origin(id));
	await page.goto(`${origin(id)}/`);
	await page.evaluate(() => document.fonts.ready);
	return { page, context, external };
}

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		for (const motion of ['none', 'full'] as const)
			test(`home: ${mode}, ${width} px, motion ${motion}`, async ({ browser }) => {
				const trees: Record<string, string> = {};
				for (const id of BRANDS) {
					const { page, context, external } = await openHome(browser, id, { mode, width, motion });
					// Nothing may widen the page (a phone would scroll sideways).
					expect(await page.evaluate(() => document.documentElement.scrollWidth), `${id}: page width`).toBe(width);
					await expect(page).toHaveScreenshot(`home-${id}-${mode}-${width}-${motion}.png`, {
						fullPage: true
					});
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

/** What has focus, independent of how it looks. */
const focused = (page: Page) =>
	page.evaluate(() => {
		const e = document.activeElement as HTMLElement | null;
		if (!e || e === document.body) return 'body';
		const name = e.getAttribute('name') ?? e.textContent?.trim().slice(0, 40) ?? '';
		return `${e.tagName.toLowerCase()}:${name}`;
	});

/** Tab to the lead form, fill it by keyboard with a bad phone, submit, read the error, fix, submit. */
async function walk(page: Page): Promise<string[]> {
	const stops: string[] = [];
	for (let i = 0; i < 30; i++) {
		await page.keyboard.press('Tab');
		const at = await focused(page);
		stops.push(at);
		if (at === 'input:name') break;
	}
	expect(stops.at(-1), 'the name field is reachable by Tab').toBe('input:name');
	await page.keyboard.type('مریم نمونه');
	await page.keyboard.press('Tab');
	stops.push(await focused(page));
	await page.keyboard.type('12');
	await page.keyboard.press('Tab');
	stops.push(await focused(page));
	await page.keyboard.type('لطفاً تماس بگیرید');
	await page.keyboard.press('Tab');
	stops.push(await focused(page));
	await Promise.all([page.waitForURL(/\/f\//), page.keyboard.press('Enter')]);
	await page.evaluate(() => document.fonts.ready);

	// The server refused the phone: focus is on it, it is marked invalid and
	// its error is its accessible description (what a screen reader reads).
	const phone = page.locator(':focus');
	await expect(phone).toHaveAttribute('name', 'phone');
	await expect(phone).toHaveAttribute('aria-invalid', 'true');
	const error = (await page.locator(`#${await phone.getAttribute('aria-describedby')}`).textContent()) ?? '';
	expect(error.length).toBeGreaterThan(0);
	await expect(phone).toHaveAccessibleDescription(error);
	stops.push(`error:${error}`);

	await page.keyboard.press('ControlOrMeta+A');
	await page.keyboard.type('09121234567');
	await Promise.all([page.waitForURL(/sent=1/), page.keyboard.press('Enter')]);
	const thanks = page.getByRole('status');
	await expect(thanks).toBeVisible();
	stops.push(`result:${(await thanks.textContent())?.trim()}`);
	return stops;
}

test('lead form by keyboard: same stops, same announced error, same result for every brand', async ({
	browser
}) => {
	const walks: Record<string, string[]> = {};
	for (const id of BRANDS) {
		const { page, context, external } = await openHome(browser, id, {
			mode: 'light',
			width: 360,
			motion: 'full'
		});
		walks[id] = await walk(page);
		expect(external).toEqual([]);
		await context.close();
	}
	expect(walks.karbaft.some((s) => s.startsWith('error:'))).toBe(true);
	for (const id of BRANDS) expect(walks[id], `${id}: keyboard walk`).toEqual(walks.karbaft);
});

test('draft brand colour → preview shows it → live unchanged → publish → live shows it', async ({
	page
}) => {
	const site = origin('publish');
	const external = await offline(page, site);
	const login = await page.request.post(`${site}/v1/auth/login`, {
		data: { username: 'admin', password: 'e2e-password-123' }
	});
	expect(login.status()).toBe(204);

	const draft = { ...SITES.publish.theme, accent: '#2E7D32' };
	// The live verdict the brand screen shows, from the same Rust function.
	const verdict = await page.request.post(`${site}/v1/theme/derive`, { data: draft });
	expect(verdict.status()).toBe(200);
	const v = await verdict.json();
	expect(v.ok).toBe(true);
	expect(v.verdict.pass).toBe(true);

	const { pageId } = queueThemeDraft('publish', 'e2e-draft-accent', draft);
	const cta = () => page.locator('.hero .btn').evaluate((e) => getComputedStyle(e).backgroundColor);

	await page.goto(`${site}/v1/changesets/e2e-draft-accent/preview/${pageId}`);
	await expect(page.locator('.preview-banner')).toBeVisible();
	expect(await cta()).toBe('rgb(46, 125, 50)');

	await page.goto(`${site}/`);
	expect(await cta(), 'the live site is unchanged').toBe('rgb(0, 107, 112)');

	const approve = await page.request.post(`${site}/v1/changesets/e2e-draft-accent/approve`);
	expect(approve.status(), await approve.text()).toBe(200);
	await page.goto(`${site}/`);
	expect(await cta(), 'published').toBe('rgb(46, 125, 50)');
	expect(external).toEqual([]);
});

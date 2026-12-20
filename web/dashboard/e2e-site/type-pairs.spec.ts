import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * Type pairs (#661): each vendored face, on the professional pack's home
 * page. A page loads exactly the font files its pair uses, all from this
 * site, and its headings and body really are drawn in them (not in a
 * fallback). Runs on its own site (`type-pairs`) because it changes the
 * site's theme.
 */
type Site = { port: number; theme: Record<string, unknown> };
const SITES = brands as unknown as Record<string, Site>;
const origin = `http://127.0.0.1:${SITES['type-pairs'].port}`;

/** pair → [heading family, body family, font files the page must load]. */
const PAIRS: Record<string, [string, string, string[]]> = {
	vazirmatn: ['Vazirmatn', 'Vazirmatn', ['vazirmatn.woff2']],
	markazi: ['Markazi Text', 'Markazi Text', ['markazi-text.woff2']],
	estedad: ['Estedad', 'Estedad', ['estedad.woff2']],
	'lalezar-vazirmatn': ['Lalezar', 'Vazirmatn', ['lalezar.woff2', 'vazirmatn.woff2']]
};

/** Sets the theme; on a version conflict the server names the current version, so retry once with it. */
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

test.describe.configure({ mode: 'serial' });

for (const [pair, [heading, body, files]] of Object.entries(PAIRS))
	test(`type pair ${pair}: its faces only, from this site, really used`, async ({ browser }) => {
		const context = await browser.newContext({ locale: 'fa-IR', timezoneId: 'Asia/Tehran', reducedMotion: 'reduce' });
		const api = context.request;
		expect((await api.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } })).status()).toBe(204);
		await setTheme(api, { ...SITES['type-pairs'].theme, type_pair: pair });
		const page = await context.newPage();
		const external: string[] = [];
		await page.route(
			(url) => url.origin !== origin,
			(route) => {
				external.push(route.request().url());
				return route.abort();
			}
		);
		const fonts: string[] = [];
		page.on('request', (r) => {
			if (r.url().endsWith('.woff2')) fonts.push(new URL(r.url()).pathname.replace('/static/', ''));
		});
		await page.setViewportSize({ width: 1280, height: 900 });
		await page.goto(`${origin}/`);
		await page.evaluate(() => document.fonts.ready);

		expect([...new Set(fonts)].sort(), 'font files loaded').toEqual([...files].sort());
		// The face that drew the text, not only the one named first in the stack.
		const used = await page.evaluate(() => {
			const loaded = [...document.fonts].filter((f) => f.status === 'loaded').map((f) => f.family.replaceAll('"', ''));
			const first = (el: Element) => getComputedStyle(el).fontFamily.split(',')[0].trim().replaceAll(/['"]/g, '');
			return { loaded, h1: first(document.querySelector('h1')!), p: first(document.querySelector('main p')!) };
		});
		expect(used.h1).toBe(heading);
		expect(used.p).toBe(body);
		for (const f of new Set([heading, body])) expect(used.loaded, `${f} loaded`).toContain(f);

		await expect(page).toHaveScreenshot(`type-pair-${pair}.png`, { fullPage: true });
		const axe = await new AxeBuilder({ page }).analyze();
		expect(axe.violations.map((v) => v.id)).toEqual([]);
		expect(external, 'requests left the site').toEqual([]);
		await context.close();
	});

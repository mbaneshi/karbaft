import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import { MEMBER_PORTS } from '../playwright.site.config';

/**
 * The visitor sign-in page (#448): `/u/sign-in` on two brands with visitor
 * sign-in on (`serve.mjs <brand> member`), light and dark × 360 and 1280 px.
 * Per combination: the page is the site's own (header, footer, language and
 * direction), nothing widens it, axe is clean, nothing is loaded from
 * another host, and a screenshot (8 baselines). The words in each language,
 * the other steps and the messages are pinned by code
 * (crates/server/tests/end_users.rs).
 */

const BRANDS = Object.keys(MEMBER_PORTS) as (keyof typeof MEMBER_PORTS)[];

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`sign-in page: ${mode}, ${width} px`, async ({ browser }) => {
			for (const id of BRANDS) {
				const origin = `http://127.0.0.1:${MEMBER_PORTS[id]}`;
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
					(url) => url.origin !== origin,
					(route) => {
						external.push(route.request().url());
						return route.abort();
					}
				);
				const res = await page.goto(`${origin}/u/sign-in`);
				expect(res?.status(), `${id}: status`).toBe(200);
				expect(res?.headers()['cache-control'], `${id}: caching`).toBe('no-store');
				await page.evaluate(() => document.fonts.ready);

				// The site's own page: its language and direction, header and footer.
				expect(await page.evaluate(() => [document.documentElement.lang, document.documentElement.dir]), `${id}: language`).toEqual(['fa', 'rtl']);
				await expect(page.locator('nav.site-nav'), `${id}: header`).toBeVisible();
				await expect(page.locator('footer.site-footer'), `${id}: footer`).toBeVisible();
				await expect(page.getByRole('heading', { level: 1 }), `${id}: heading`).toHaveText('ورود');

				// The form: the number field keeps its name, hint for the browser and direction.
				const phone = page.locator('.member input[name="phone"]');
				await expect(phone).toHaveAttribute('autocomplete', 'tel');
				await expect(phone).toHaveAttribute('dir', 'ltr');
				await expect(phone).toHaveAccessibleName('شمارهٔ موبایل');
				await expect(page.locator('.member button[type="submit"]')).toHaveText('فرستادن کد');

				// Nothing may widen the page (a phone would scroll sideways).
				expect(await page.evaluate(() => document.documentElement.scrollWidth), `${id}: page width`).toBe(width);

				await expect(page).toHaveScreenshot(`member-sign-in-${id}-${mode}-${width}.png`, { fullPage: true });
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
		});

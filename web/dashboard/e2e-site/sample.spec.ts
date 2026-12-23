import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import { SAMPLE_PORT } from '../playwright.site.config';

/**
 * A sample site says so: the home page of a site with the sample marker
 * carries the line above its header, at 360 and 1280 px.
 */
const site = `http://127.0.0.1:${SAMPLE_PORT}`;

for (const width of [360, 1280])
	test(`sample strip: ${width} px`, async ({ page }) => {
		const external: string[] = [];
		await page.route(
			(url) => url.origin !== site,
			(route) => {
				external.push(route.request().url());
				return route.abort();
			}
		);
		await page.setViewportSize({ width, height: 900 });
		await page.goto(`${site}/`);
		await page.evaluate(() => document.fonts.ready);
		await expect(page.getByRole('complementary').first()).toHaveClass('sample-strip');
		expect(await page.evaluate(() => document.documentElement.scrollWidth), 'page width').toBe(width);
		await expect(page).toHaveScreenshot(`sample-home-${width}.png`, { fullPage: true });
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		expect(external, 'requests left the site').toEqual([]);
	});

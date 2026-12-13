import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { LESSONS } from '../src/lib/lessons';
import { expect, MODES, open, SIZES, test } from './fixtures';
import FIXTURE from './fixtures/settings.json' with { type: 'json' };

/**
 * The guide and its lessons (#202): the list and the domain lesson
 * screenshotted at 360/1280 × light/dark and axe clean; nothing scrolls
 * sideways at 360; the settings screens link to their lessons.
 */
const PAGES = [
	{ name: 'guide', path: '/guide', shot: 'guide', ready: 'ul.lessons' },
	{ name: 'lesson domain', path: '/guide/domain', shot: 'lesson-domain', ready: 'h1' }
];

for (const p of PAGES) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`${p.name} ${size.name} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await open(page, p.path, mode);
				await page.waitForSelector(p.ready);
				await expect(page).toHaveScreenshot(`${p.shot}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
	for (const mode of MODES) {
		test(`${p.name} is axe clean (${mode})`, async ({ page, external }) => {
			void external;
			await page.setViewportSize({ width: 1280, height: 860 });
			await open(page, p.path, mode);
			await page.waitForSelector(p.ready);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

test('nothing scrolls sideways at 360', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	for (const path of ['/guide', ...LESSONS.map((l) => `/guide/${l.id}`)]) {
		await open(page, path, 'light');
		await page.waitForSelector('h1');
		const wide = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
		expect(wide, path).toBeLessThanOrEqual(0);
	}
});

async function mockSettings(page: Page) {
	await page.route('**/v1/schema', (route) => route.fulfill({ json: FIXTURE.schema }));
	await page.route('**/v1/settings/*', (route) => {
		const g = new URL(route.request().url()).pathname.split('/').pop()!;
		const value = (FIXTURE.defaults as Record<string, unknown>)[g] ?? {};
		return route.fulfill({ json: { value, version: 1 } });
	});
}

test('the settings page for the site links to two lessons', async ({ page, external }) => {
	void external;
	await mockSettings(page);
	await open(page, '/settings/site', 'light');
	const header = page.locator('header.page-header');
	await expect(header.getByRole('link', { name: 'سایت' })).toHaveAttribute('href', '/admin/guide/website');
	await expect(header.getByRole('link', { name: 'دامنه' })).toHaveAttribute('href', '/admin/guide/domain');
	await expect(header.getByRole('link')).toHaveCount(2);
	await header.getByRole('link', { name: 'دامنه' }).click();
	await expect(page).toHaveURL(/\/admin\/guide\/domain$/);
});

test('the notifications settings page links to the sms lesson', async ({ page, external }) => {
	void external;
	await mockSettings(page);
	await open(page, '/settings/notify', 'light');
	await page.waitForSelector('form.schema-form');
	const link = page.locator('header.page-header').getByRole('link', { name: 'این چیست؟' });
	await expect(link).toHaveCount(1);
	await expect(link).toHaveAttribute('href', /\/guide\/sms$/);
});

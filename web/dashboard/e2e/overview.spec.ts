import AxeBuilder from '@axe-core/playwright';
import { CHEERED_KEY } from '../src/lib/components/patterns/onboardingStore';
import { expect, MODES, open, SIZES, test } from './fixtures';
import { mock } from './overviewMock';
import type { Page } from '@playwright/test';

/** Two visitors' requests nobody handled yet, made up. */
async function requests(page: Page) {
	const row = (id: string, name: string, phone: string) => ({ id, version: 1, updated_at: '2026-12-08T07:00:00.000Z', data: { name, phone, status: 'new' } });
	const json = { items: [row('a', 'مراجعه‌کنندهٔ نمونهٔ یک', '09000000001'), row('b', 'مراجعه‌کنندهٔ نمونهٔ دو', '09000000002')], next: null };
	// The list only shows with the requests module on.
	const modules = [{ id: 'leads', enabled: true, label: 'درخواست‌ها', entities: [] }, { name: 'blog', enabled: true, entities: [{ type: 'post', label: 'نوشته', label_plural: 'وبلاگ' }] }];
	await page.route('**/v1/modules', (route) => route.fulfill({ json: modules }));
	await page.route('**/v1/entities/lead?*', (route) => route.fulfill({ json }));
}

/**
 * The dashboard home, the site overview (polish note 65): screenshotted at
 * 360/1280 × light/dark and axe clean. The API is mocked here, on top of
 * `fixtures.ts` (its clock is 17 Azar 1405, 2026-12-08).
 */
for (const size of SIZES) {
	for (const mode of MODES) {
		test(`overview ${size.name} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize(size);
			await mock(page);
			await requests(page);
			await page.addInitScript((k) => localStorage.setItem(k, '1'), CHEERED_KEY);
			await open(page, '/', mode);
			await expect(page.getByTestId('services')).toBeVisible();
			await expect(page.getByTestId('today')).toContainText('۵۷');
			await expect(page.getByTestId('new-requests')).toBeVisible();
			await expect(page).toHaveScreenshot(`overview-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}

for (const mode of MODES) {
	test(`overview is axe clean (${mode})`, async ({ page, external }) => {
		void external;
		await page.setViewportSize({ width: 1280, height: 860 });
		await mock(page);
		await requests(page);
		await page.addInitScript((k) => localStorage.setItem(k, '1'), CHEERED_KEY);
		await open(page, '/', mode);
		await expect(page.getByTestId('new-requests')).toBeVisible();
		const result = await new AxeBuilder({ page }).analyze();
		expect(result.violations).toEqual([]);
	});
}

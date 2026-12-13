import AxeBuilder from '@axe-core/playwright';
import { CHEERED_KEY } from '../src/lib/components/patterns/onboardingStore';
import { expect, MODES, open, SIZES, test } from './fixtures';
import { mock } from './overviewMock';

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
		await page.addInitScript((k) => localStorage.setItem(k, '1'), CHEERED_KEY);
			await page.addInitScript((k) => localStorage.setItem(k, '1'), CHEERED_KEY);
			await open(page, '/', mode);
			await expect(page.getByTestId('services')).toBeVisible();
			await expect(page.getByTestId('today')).toContainText('۵۷');
			await expect(page).toHaveScreenshot(`overview-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}

for (const mode of MODES) {
	test(`overview is axe clean (${mode})`, async ({ page, external }) => {
		void external;
		await page.setViewportSize({ width: 1280, height: 860 });
		await mock(page);
		await page.addInitScript((k) => localStorage.setItem(k, '1'), CHEERED_KEY);
		await open(page, '/', mode);
		await expect(page.getByTestId('services')).toBeVisible();
		const result = await new AxeBuilder({ page }).analyze();
		expect(result.violations).toEqual([]);
	});
}

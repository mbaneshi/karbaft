import AxeBuilder from '@axe-core/playwright';
import { expect, MODES, open, SIZES, test } from './fixtures';
import { mock, steps } from './overviewMock';

/**
 * The owner's first-run checklist on the dashboard home (#202): three states
 * screenshotted at 360/1280 × light/dark, axe clean when open, and reachable
 * with the keyboard. The home's other endpoints are mocked as in
 * `overview.spec.ts`; only `/v1/onboarding` differs.
 */
const STATES = {
	'all-open': steps([]),
	'some-done': steps(['name', 'logo']),
	finished: steps(['name', 'contact', 'logo', 'privacy', 'bale', 'first_post'])
} as const;

for (const [state, answer] of Object.entries(STATES)) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`onboarding ${state} ${size.name} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await mock(page, answer);
				await open(page, '/', mode);
				await expect(page.getByTestId('services')).toBeVisible();
				await expect(page.getByTestId('onboarding')).toBeVisible();
				await expect(page).toHaveScreenshot(`onboarding-${state}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
}

for (const mode of MODES) {
	test(`onboarding is axe clean (${mode})`, async ({ page, external }) => {
		void external;
		await page.setViewportSize({ width: 1280, height: 860 });
		await mock(page, STATES['all-open']);
		await open(page, '/', mode);
		await expect(page.getByTestId('onboarding')).toBeVisible();
		const result = await new AxeBuilder({ page }).analyze();
		expect(result.violations).toEqual([]);
	});
}

test('onboarding: Tab reaches the first «انجام» and Enter follows it', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await mock(page, STATES['all-open']);
	await open(page, '/', 'light');
	const first = page.getByTestId('onboarding').getByRole('link', { name: /^انجام/ }).first();
	await expect(first).toBeVisible();
	await expect(first).toHaveAttribute('href', '/admin/settings/site');
	let reached = false;
	for (let i = 0; i < 80 && !reached; i++) {
		await page.keyboard.press('Tab');
		reached = await first.evaluate((el) => el === document.activeElement);
	}
	expect(reached, 'Tab never reached the first «انجام»').toBe(true);
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/\/admin\/settings\/site$/);
});

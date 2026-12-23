import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * Colleagues: the list, and the question about the owner alerts before
 * someone is switched off, at 360/1280 × light/dark, both axe clean. The API
 * is mocked; every name and number is a sample.
 */
const person = (id: string, username: string, role: string, active = true) => ({
	id,
	username,
	phone: role === 'admin' ? null : '09120000000',
	role,
	active
});

async function mock(page: Page) {
	await page.route('**/v1/commands/users.list', (route) =>
		route.fulfill({
			json: [
				person('u1', 'admin', 'admin'),
				person('u2', 'sample-secretary', 'secretary'),
				person('u3', 'sample-writer', 'writer', false)
			]
		})
	);
	await page.route('**/v1/colleagues/u2/alerts', (route) =>
		route.fulfill({ json: { sms_phone: '09120000000', bale: true, theirs_sms: true, theirs_bale: false } })
	);
}

type View = 'list' | 'off';

async function show(page: Page, view: View, mode: (typeof MODES)[number]) {
	await mock(page);
	await open(page, '/colleagues', mode);
	await page.getByText('sample-writer').waitFor();
	if (view === 'off') {
		await page.getByRole('button', { name: 'خاموش کردن' }).click();
		await page.getByTestId('alerts').waitFor();
	}
}

for (const view of ['list', 'off'] as const) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`colleagues ${view} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, view, mode);
				await expect(page).toHaveScreenshot(`colleagues-${view}-${size.width}-${mode}.png`, { fullPage: view === 'list' });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: colleagues ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

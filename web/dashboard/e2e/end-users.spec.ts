import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * Site users (#91, polish notes 68–69): the list after a last-4 search (the
 * search row stays on one line on a phone, numbers masked) and the empty
 * state when SMS sign-in is not switched on, at 360/1280 × light/dark, both
 * axe clean. The API is mocked here.
 */
const row = (id: string, day: number) => ({
	key: id,
	version: null,
	cells: {
		id: { state: 'value', value: id },
		phone: { state: 'masked' },
		created_at: { state: 'value', value: `2026-12-0${day}T10:00:00.000Z` },
		last_seen_at: { state: 'value', value: '2026-12-08T08:30:00.000Z' },
		sessions: { state: 'value', value: 1 }
	}
});

const COLUMNS = ['id', 'phone', 'created_at', 'last_seen_at', 'sessions'];

type View = 'last4' | 'off';

async function mock(page: Page, view: View) {
	await page.route('**/v1/end-users**', (route) => {
		const phone = new URL(route.request().url()).searchParams.get('phone');
		if (view === 'off') {
			return route.fulfill({ json: { columns: COLUMNS, rows: [], next: null, total: 0, sign_in: { enabled: false, sms: false } } });
		}
		const rows = phone ? [row('eu-b', 5), row('eu-a', 3)] : [row('eu-c', 7), row('eu-b', 5), row('eu-a', 3)];
		return route.fulfill({ json: { columns: COLUMNS, rows, next: null, total: 3, sign_in: { enabled: true, sms: true } } });
	});
}

async function show(page: Page, view: View, mode: (typeof MODES)[number]) {
	await mock(page, view);
	await open(page, '/end-users', mode);
	if (view === 'off') {
		await page.getByTestId('how').waitFor();
		return;
	}
	await page.getByText('eu-c').waitFor();
	await page.getByLabel('جست‌وجوی شمارهٔ موبایل').fill('۴۵۶۷');
	await page.getByRole('button', { name: 'پیدا کن' }).click();
	await page.getByTestId('last4-note').waitFor();
}

for (const view of ['last4', 'off'] as const) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`end users ${view} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, view, mode);
				await expect(page).toHaveScreenshot(`end-users-${view}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: end users ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

test('the search row stays on one line on a phone', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 800 });
	await show(page, 'last4', 'light');
	const input = await page.getByLabel('جست‌وجوی شمارهٔ موبایل').boundingBox();
	const find = await page.getByRole('button', { name: 'پیدا کن' }).boundingBox();
	expect(input && find).toBeTruthy();
	expect(Math.abs(input!.y - find!.y)).toBeLessThan(2);
});

test('on a phone the list keeps its column names for a screen reader, and the keyboard can enter it', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 800 });
	await show(page, 'last4', 'light');
	// No column of this list sorts, so no head is drawn; its row must not be left empty.
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	const heads = page.getByRole('columnheader');
	await expect(heads).toHaveCount(5);
	const row = page.locator('thead tr');
	const calm = await row.boundingBox();
	const stop = page.locator('table [tabindex="0"]');
	await stop.focus();
	await expect(stop).toBeFocused();
	// Focus is never on something unseen.
	expect((await stop.boundingBox())!.width).toBeGreaterThan(20);
	await page.keyboard.press('ArrowDown');
	await expect(page.locator('tbody [tabindex="0"]')).toBeFocused();
	expect(await row.boundingBox()).toEqual(calm);
});

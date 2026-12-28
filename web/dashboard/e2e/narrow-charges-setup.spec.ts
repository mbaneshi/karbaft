import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * The pasted table of leases at 360 px with names that have no place to break: nothing reaches
 * past the screen. Every name is invented.
 */
const LONG = 'sample.address.'.repeat(4) + '@example.invalid';
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

async function mock(page: Page) {
	await page.route('**/v1/entities/**', (route) => {
		const [type, id] = new URL(route.request().url()).pathname.split('/').slice(3);
		const rows: Record<string, ReturnType<typeof row>[]> = {
			charges_building: [row('b1', { title: 'ساختمان نمونه' })]
		};
		return route.fulfill({ json: id ? rows[type][0] : { items: rows[type] ?? [], refTitles: {} } });
	});
}

/** Nothing in the page's body scrolls or sticks out sideways. */
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

test('charges-setup fits 360 px with long names', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page);
	await open(page, '/charges/setup', 'light');
	await page.locator('#setup-table').fill(`1, ${LONG}, , 8500000, 1405/01/01`);
	await page.getByRole('listitem').filter({ hasText: LONG }).waitFor();
	expect(await fits(page)).toBe(0);
});

import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * The rent month at 360 px with names that have no place to break: nothing reaches
 * past the screen. Every name is invented.
 */
const LONG = 'sample.address.'.repeat(4) + '@example.invalid';
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

async function mock(page: Page) {
	await page.route('**/v1/entities/**', (route) => {
		const [type, id] = new URL(route.request().url()).pathname.split('/').slice(3);
		const rows: Record<string, ReturnType<typeof row>[]> = {
			charges_building: [row('b1', { title: LONG })],
			charges_unit: [row('u1', { label: '1', building: 'b1' })]
		};
		return route.fulfill({ json: id ? rows[type][0] : { items: rows[type] ?? [], refTitles: {} } });
	});
	await page.route('**/v1/commands/**', (route) => {
		const answers: Record<string, unknown> = {
			'charges.month.view': { month: '1405-09', posted: false, expected_rial: 1_255_000_000_000, received_rial: 0, owed_rial: 85_000_000, owing: [{ lease: 'l1', unit: 'u1', unit_label: '1', tenant_name: LONG, has_phone: true, owed_rial: 85_000_000, reminded_at: null }] },
			'charges.leases.ending': { leases: [] }
		};
		return route.fulfill({ json: answers[new URL(route.request().url()).pathname.split('/').pop()!] ?? {} });
	});
}

/** Nothing in the page's body scrolls or sticks out sideways. */
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

test('charges fits 360 px with long names', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page);
	await open(page, '/charges', 'light');
	await page.getByText(LONG).first().waitFor();
	expect(await fits(page)).toBe(0);
});

import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * A unit’s account at 360 px with names that have no place to break: nothing reaches
 * past the screen. Every name is invented.
 */
const LONG = 'sample.address.'.repeat(4) + '@example.invalid';
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

async function mock(page: Page) {
	await page.route('**/v1/entities/**', (route) => {
		const [type, id] = new URL(route.request().url()).pathname.split('/').slice(3);
		const rows: Record<string, ReturnType<typeof row>[]> = {
			charges_unit: [row('u1', { label: '1' })],
			charges_lease: []
		};
		return route.fulfill({ json: id ? rows[type][0] : { items: rows[type] ?? [], refTitles: {} } });
	});
	await page.route('**/v1/commands/**', (route) => {
		const answers: Record<string, unknown> = {
			'charges.unit.account': { balance_rial: 0, lines: [{ id: 1, lease: 'l1', month: '1405-09', amount_rial: 85_000_000, title: LONG, paid_on: '2026-12-01', tracking: '1'.repeat(40), reverses: null, reversed: false }] }
		};
		return route.fulfill({ json: answers[new URL(route.request().url()).pathname.split('/').pop()!] ?? {} });
	});
}

/** Nothing in the page's body scrolls or sticks out sideways. */
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

test('charges-unit fits 360 px with long names', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page);
	await open(page, '/charges/unit/u1', 'light');
	await page.getByText(LONG).waitFor();
	expect(await fits(page)).toBe(0);
});

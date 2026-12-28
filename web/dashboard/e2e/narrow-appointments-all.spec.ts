import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * The list of every booking at 360 px with names that have no place to break: nothing reaches
 * past the screen. Every name is invented.
 */
const LONG = 'sample.address.'.repeat(4) + '@example.invalid';
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

async function mock(page: Page) {
	await page.route('**/v1/modules', (route) =>
		route.fulfill({ json: [{ id: 'appointments', name: 'appointments', enabled: true, entities: [{ type: 'booking', label: 'b', label_plural: 'b', schema: { type: 'object', properties: {} } }] }] })
	);
	await page.route('**/v1/commands/**', (route) => {
		const answers: Record<string, unknown> = {
			'appointment.upcoming': { bookings: [{ id: 'b1', date: '2026-12-10', day_label: '۱۹ آذر', start_label: '09:00', service: LONG, provider: LONG, name: LONG, mobile: '09120000000', status: 'booked', tracking_code: 'SAMPLE', updated_at: '2026-12-07T08:00:00Z' }], waiting: 0 }
		};
		return route.fulfill({ json: answers[new URL(route.request().url()).pathname.split('/').pop()!] ?? {} });
	});
}

/** Nothing in the page's body scrolls or sticks out sideways. */
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

test('appointments-all fits 360 px with long names', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page);
	await open(page, '/appointments/all', 'light');
	await page.getByRole('table').waitFor();
	expect(await fits(page)).toBe(0);
});

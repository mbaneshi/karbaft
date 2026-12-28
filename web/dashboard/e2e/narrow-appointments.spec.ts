import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * The day of bookings at 360 px with names that have no place to break: nothing reaches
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
			'appointment.upcoming': { bookings: [], waiting: 0 },
			'appointment.day': { date_label: '۱۷ آذر', providers: [{ id: 'd1', name: LONG, bookings: [{ id: 'b1', start_label: '09:00', end_label: '09:30', service: LONG, service_id: 's1', status: 'booked', name: LONG, mobile: '09120000000', tracking_code: 'SAMPLE', allowed: [], movable: false }] }] }
		};
		return route.fulfill({ json: answers[new URL(route.request().url()).pathname.split('/').pop()!] ?? {} });
	});
}

/** Nothing in the page's body scrolls or sticks out sideways. */
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

test('appointments fits 360 px with long names', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page);
	await open(page, '/appointments', 'light');
	await page.getByTestId('provider-column').waitFor();
	expect(await fits(page)).toBe(0);
});

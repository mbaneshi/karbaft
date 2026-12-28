import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * The closed days at 360 px with names that have no place to break: nothing reaches
 * past the screen. Every name is invented.
 */
const LONG = 'sample.address.'.repeat(4) + '@example.invalid';
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

async function mock(page: Page) {
	await page.route('**/v1/entities/**', (route) => {
		const [type, id] = new URL(route.request().url()).pathname.split('/').slice(3);
		const rows: Record<string, ReturnType<typeof row>[]> = {
			availability_override: [row('o1', { from: '2026-12-20', until: '2026-12-22', kind: 'closed', provider: 'd1' })],
			location: [],
			provider: [row('d1', { name: LONG })]
		};
		return route.fulfill({ json: id ? rows[type][0] : { items: rows[type] ?? [], refTitles: {} } });
	});
}

/** Nothing in the page's body scrolls or sticks out sideways. */
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

test('appointments-closed fits 360 px with long names', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page);
	await open(page, '/appointments/closed', 'light');
	await page.locator('#closed-list').waitFor();
	await page.getByText(LONG).first().waitFor({ state: 'attached' });
	expect(await fits(page)).toBe(0);
});

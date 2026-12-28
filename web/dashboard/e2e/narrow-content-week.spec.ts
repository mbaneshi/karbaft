import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * The week’s plan at 360 px with names that have no place to break: nothing reaches
 * past the screen. Every name is invented.
 */
const LONG = 'sample.address.'.repeat(4) + '@example.invalid';
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

async function mock(page: Page) {
	await page.route('**/v1/commands/**', (route) => {
		const answers: Record<string, unknown> = {
			'content.plan.week': { today: '2026-12-08', missed: [], days: [{ day: '2026-12-08', items: [{ id: 'i1', post_id: 'p1', channel: 'site', day: '2026-12-08', title: LONG, text: LONG, state: 'planned' }] }], posts: [], channel: true, handle: '@sample', bot: true }
		};
		return route.fulfill({ json: answers[new URL(route.request().url()).pathname.split('/').pop()!] ?? {} });
	});
}

/** Nothing in the page's body scrolls or sticks out sideways. */
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

test('content-week fits 360 px with long names', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page);
	await open(page, '/content/week', 'light');
	await page.getByTestId('day').waitFor();
	expect(await fits(page)).toBe(0);
});

import type { Page } from '@playwright/test';
import { expect, open, test } from './fixtures';

/*
 * Conversations at 360 px with names that have no place to break: nothing reaches
 * past the screen. Every name is invented.
 */
const LONG = 'sample.address.'.repeat(4) + '@example.invalid';
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

async function mock(page: Page) {
	await page.route('**/v1/commands/**', (route) => {
		const answers: Record<string, unknown> = {
			'channels.threads': { items: [{ id: 't1', channel: 'sms', contact_id: 'c1', contact_name: LONG, address_masked: '…000', state: 'open', unread: 1, last_at: '2026-12-07T08:00:00Z', last_preview_masked: 'received' }] },
			'channels.thread': { thread: { id: 't1', channel: 'sms', address_masked: '…000', state: 'open', unread: 0, last_in_at: null, last_out_at: null }, contact: { id: 'c1', name: LONG }, messages: [{ id: 'm1', direction: 'in', origin: 'x', body: LONG, at: '2026-12-07T08:00:00Z', stage: null, why: null, refused: null }] }
		};
		return route.fulfill({ json: answers[new URL(route.request().url()).pathname.split('/').pop()!] ?? {} });
	});
}

/** Nothing in the page's body scrolls or sticks out sideways. */
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);

test('channels fits 360 px with long names', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page);
	await open(page, '/channels', 'light');
	await page.getByRole('button', { name: LONG }).click();
	await page.getByRole('listitem').filter({ hasText: LONG }).nth(1).waitFor();
	expect(await fits(page)).toBe(0);
});

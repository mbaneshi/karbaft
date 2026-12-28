import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * Plans (#92): the catalogue and the purchases tab screenshotted at
 * 360/1280 × light/dark, both axe clean. The API is mocked here.
 */
const plan = (id: string, name: string, price: number, days: number, quotas: Record<string, number>, active = true) => ({
	id,
	slug: id,
	name,
	description: 'برای کسانی که فایل‌های بزرگ می‌فرستند.',
	price_rial: price,
	duration_days: days,
	quotas,
	active,
	position: 0,
	version: 1,
	created_at: '2026-12-01T10:00:00.000Z',
	updated_at: '2026-12-01T10:00:00.000Z'
});

const purchase = (id: string, status: string, receipt: number | null) => ({
	id,
	at: '2026-12-07T10:00:00.000Z',
	subject_id: `subject-${id}`,
	plan_id: 'pro',
	plan_name: 'حرفه‌ای',
	amount_rial: 1_500_000,
	duration_days: 30,
	quotas: {},
	status,
	receipt_no: receipt,
	paid_at: receipt ? '2026-12-07T10:01:00.000Z' : null,
	ref_number: receipt ? '12312' : null,
	refund_rial: status === 'refunded' ? 1_500_000 : null,
	refunded_at: status === 'refunded' ? '2026-12-08T08:00:00.000Z' : null,
	refund_note: null,
	einvoice_ref: null,
	starts_at: receipt ? '2026-12-07T10:01:00.000Z' : null,
	expires_at: receipt ? '2027-01-06T10:01:00.000Z' : null
});

const PLANS: Record<string, unknown> = {
	'/v1/plans': {
		items: [
			plan('basic', 'پایه', 500_000, 30, { storage_bytes: 2_000_000_000, max_file_bytes: 500_000_000 }),
			plan('pro', 'حرفه‌ای', 1_500_000, 30, { storage_bytes: 10_000_000_000, share_links: 50 }),
			plan('old', 'طرح قدیمی', 900_000, 90, {}, false)
		]
	},
	'/v1/plans/purchases': {
		items: [purchase('a', 'paid', 2), purchase('b', 'pending', null), purchase('c', 'refunded', 1)],
		next: null
	}
};

async function mock(page: Page) {
	await page.route('**/v1/plans**', (route) => {
		const path = new URL(route.request().url()).pathname;
		return path in PLANS ? route.fulfill({ json: PLANS[path] }) : route.fulfill({ status: 404, json: { title: 'x', detail: path } });
	});
}

async function show(page: Page, tab: 'plans' | 'purchases', mode: (typeof MODES)[number]) {
	await mock(page);
	await open(page, '/plans', mode);
	if (tab === 'purchases') await page.getByRole('tab', { name: 'خریدها' }).click();
	await page.getByText(tab === 'plans' ? 'طرح قدیمی' : 'subject-a').waitFor();
}

for (const tab of ['plans', 'purchases'] as const) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`plans ${tab} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, tab, mode);
				await expect(page).toHaveScreenshot(`plans-${tab}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: plans ${tab} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, tab, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

test('a slow save keeps the keyboard focus on its button, and is sent once', async ({ page, external }) => {
	void external;
	await mock(page);
	let sent = 0;
	let answer = () => {};
	const held = new Promise<void>((resolve) => (answer = resolve));
	await page.route('**/v1/**', async (route) => {
		if (route.request().method() === 'GET') return route.fallback();
		sent++;
		await held;
		return route.fulfill({ status: 500, json: { title: 'x', detail: 'x', code: 'internal' } });
	});
	await open(page, '/plans', 'light');
	await page.getByRole('button', { name: 'ویرایش' }).first().click();
	const dialog = page.getByRole('dialog');
	const save = dialog.locator('button[type="submit"]');
	await save.focus();
	await page.keyboard.press('Enter');
	await expect(save).toHaveAttribute('aria-busy', 'true');
	await expect(save).toBeFocused();
	// again on the button, by mouse, and by Enter in a field of the form
	await page.keyboard.press('Space');
	await save.click({ force: true });
	await dialog.locator('#plan-name').press('Enter');
	await save.focus();
	expect(sent).toBe(1);
	answer();
	await expect(save).not.toHaveAttribute('aria-busy', 'true');
	await expect(save).toBeFocused();
	await page.keyboard.press('Enter');
	await expect.poll(() => sent).toBe(2);
});

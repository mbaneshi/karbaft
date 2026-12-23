import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';
import DEMO from './fixtures/fleet-demo-entity.json' with { type: 'json' };

/**
 * «نمونه‌سایت» on the control room, the generated screens of `fleet_demo`: the
 * list, a demo the check refused (with why and what to do) and a ready one, at
 * 360/1280 × light/dark, axe clean. The API is mocked; the entity description
 * in `fixtures/fleet-demo-entity.json` is what `modules.list` serves.
 */
const row = (id: string, data: Record<string, unknown>) => ({
	id,
	version: 3,
	updated_at: '2026-12-08T08:50:00.000Z',
	data: { still: null, listed: true, failed: '', advice: '', failures: 0, checked_at: '2026-12-08T08:50:00.000Z', ...data }
});

const DOWN = row('d1', {
	trade: 'dental',
	title: 'نمونهٔ دندان‌پزشکی',
	address: 'https://dental.karbaft.ir',
	check_result: 'down',
	failed: 'phone privacy',
	advice:
		'صفحهٔ اول پیوند تلفن دارد؛ آن را بردارید.\nدر تنظیمات همان سایت «نمونهٔ عمومی» را روشن کنید، یا صفحهٔ حریم خصوصی بسازید و در صفحهٔ اول پیوند دهید.',
	failures: 3
});
const UP = row('d2', {
	trade: 'beauty',
	title: 'نمونهٔ سالن زیبایی',
	address: 'https://beauty.karbaft.ir',
	check_result: 'up'
});

const VIEWS = { list: '/e/fleet_demo', down: '/e/fleet_demo/d1', ready: '/e/fleet_demo/d2' } as const;
type View = keyof typeof VIEWS;

async function mock(page: Page) {
	await page.route('**/v1/site/info', (route) =>
		route.fulfill({ json: { site_name: 'کاربافت', operator_name: 'کاربافت', bale_bot: true, control_room: true } })
	);
	await page.route('**/v1/modules', (route) =>
		route.fulfill({ json: [{ id: 'fleet', name: 'fleet', enabled: true, entities: [DEMO] }] })
	);
	await page.route('**/v1/entities/fleet_demo**', (route) => {
		const path = new URL(route.request().url()).pathname;
		if (route.request().method() === 'PUT') return route.fulfill({ json: { version: 4 } });
		if (path.endsWith('/revisions')) return route.fulfill({ json: { items: [] } });
		if (path.endsWith('/d1')) return route.fulfill({ json: DOWN });
		if (path.endsWith('/d2')) return route.fulfill({ json: UP });
		return route.fulfill({ json: { items: [DOWN, UP], next: null } });
	});
}

async function show(page: Page, view: View, mode: (typeof MODES)[number]) {
	await mock(page);
	await open(page, VIEWS[view], mode);
	if (view === 'list') await page.getByText('نمونهٔ سالن زیبایی').waitFor();
	else await page.getByLabel('دلیل رد و کار لازم').waitFor();
}

for (const view of ['list', 'down', 'ready'] as const) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`fleet demos ${view} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, view, mode);
				const wide = await page.evaluate(() => document.documentElement.scrollWidth);
				expect(wide, 'no sideways scroll').toBeLessThanOrEqual(size.width);
				await expect(page).toHaveScreenshot(`fleet-demos-${view}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: fleet demos ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

test('a refused demo says what to do, in Persian', async ({ page, external }) => {
	void external;
	await show(page, 'down', 'light');
	await expect(page.getByLabel('دلیل رد و کار لازم')).toHaveValue(/در تنظیمات همان سایت «نمونهٔ عمومی» را روشن کنید/);
	await expect(page.locator('#main')).not.toContainText('privacy');
});

test('saving keeps the hidden codes of the check', async ({ page, external }) => {
	void external;
	await show(page, 'down', 'light');
	await page.getByLabel('عنوان', { exact: true }).fill('مطب نمونه');
	const put = page.waitForRequest((r) => r.method() === 'PUT');
	await page.getByRole('button', { name: 'ذخیره' }).click();
	expect((await put).postDataJSON().data).toMatchObject({ failed: 'phone privacy', failures: 3 });
});

test('the list shows each demo\'s last check', async ({ page, external }) => {
	void external;
	await show(page, 'list', 'light');
	await expect(page.getByText('از کار افتاده', { exact: true })).toBeVisible();
	await expect(page.getByText('سالم', { exact: true })).toBeVisible();
});

test('what the check writes takes no input', async ({ page, external }) => {
	void external;
	await show(page, 'down', 'light');
	await expect(page.getByLabel('نتیجهٔ آخرین بررسی')).toBeDisabled();
	await expect(page.getByLabel('زمان آخرین بررسی')).toBeDisabled();
	await expect(page.getByLabel('دلیل رد و کار لازم')).not.toBeEditable();
});

test('a save shows what the server kept', async ({ page, external }) => {
	void external;
	await show(page, 'down', 'light');
	await page.getByLabel('عنوان', { exact: true }).fill('مطب نمونه');
	const reread = page.waitForRequest((r) => r.method() === 'GET' && r.url().endsWith('/v1/entities/fleet_demo/d1'));
	await page.getByRole('button', { name: 'ذخیره' }).click();
	await reread;
});

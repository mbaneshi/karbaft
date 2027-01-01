import type { Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * Conformance for the catalog entries (spec FD-27): each entry's gallery page
 * renders it from its fixtures only; every page is screenshotted at 360 and
 * 1280 px in light and dark and must be axe clean. Overlay fixtures (#618)
 * are found on the page, not listed here: each is opened through its trigger,
 * screenshotted and audited while open, closed with Escape, and focus must be
 * back on its trigger; one is open at a time. Keyboard walks for the data
 * table follow.
 */
const ENTRIES = [
	'access-key-form',
	'answer-view',
	'appointments-day',
	'avatar',
	'badge',
	'bar-chart',
	'booking-switches',
	'button',
	'charges-setup',
	'checkbox',
	'client-notice',
	'closing-form',
	'colleague-list',
	'combobox',
	'command-bar',
	'content-week',
	'conversation',
	'crm-import',
	'crm-pipeline',
	'crm-queue',
	'daftar-query',
	'daftar-tables',
	'data-table',
	'date-picker',
	'date-range-picker',
	'dialog',
	'donut-chart',
	'empty-state',
	'end-users-list',
	'entity-form',
	'error-panel',
	'field',
	'file-picker',
	'files-grid',
	'follow-status',
	'guide-lessons',
	'history-diff',
	'host-list',
	'icon',
	'inbox-list',
	'iran-map',
	'jalali-calendar',
	'json-view',
	'language-switch',
	'language-switches',
	'lesson',
	'lesson-links',
	'line-chart',
	'link',
	'list-detail',
	'ltr',
	'modules-list',
	'number-field',
	'onboarding-checklist',
	'outbox-cards',
	'photo-card',
	'plain-table',
	'plans-board',
	'record-view',
	'report-panel',
	'request-list',
	'sales-board',
	'screen-guide',
	'select',
	'sheet',
	'shop-orders',
	'shop-products',
	'site-fleet',
	'site-requests',
	'skeleton',
	'sparkline',
	'stacked-bar-chart',
	'stat-card',
	'stepper',
	'studio-list',
	'tabs',
	'text-field',
	'toaster',
	'toggle',
	'toggle-group',
	'tooltip',
	'translation-editor',
	'usage-figures',
	'view-action',
	'view-footnote',
	'view-grid',
	'view-head',
	'view-map',
	'view-range',
	'view-section',
	'view-stack',
	'view-tabs',
	'wallet-figures',
	'wallet-topup',
	'world-map',
];

/** The composable entries: each is drawn from its view Definition through ViewTree too (UI primitives stage 6b-1). */
const TREE = [
	'bar-chart',
	'data-table',
	'donut-chart',
	'entity-form',
	'host-list',
	'inbox-list',
	'line-chart',
	'list-detail',
	'record-view',
	'report-panel',
	'request-list',
	'stat-card',
	'wallet-figures'
];

test('the catalog index lists every entry', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit/catalog', 'light');
	const ids = await page.locator('.entries .meta').allTextContents();
	expect(ids.map((t) => t.split(' · ')[0]).sort()).toEqual(ENTRIES);
});

/** The answers one entry asks for and the shared mocks do not hold; invented. */
async function answers(page: Page, id: string) {
	if (id !== 'files-grid') return;
	const file = { id: 'f1', subject_id: 'site', kind: 'file', filename: 'sample.pdf', content_type: 'application/pdf', size_bytes: 24_576, state: 'ready', created_at: '2026-12-07T10:00:00.000Z', expires_at: null };
	const quota = { subject_id: 'site', max_bytes: 104_857_600, used_bytes: 24_576, reserved_bytes: 0, available_bytes: 104_833_024, max_file_bytes: 10_485_760, max_small_bytes: 5_242_880, backend: 'local' };
	await page.route('**/v1/storage/**', (route) => route.fulfill({ json: route.request().url().includes('/quota') ? quota : { items: [file], next: null } }));
}

for (const id of ENTRIES) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`${id} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await answers(page, id);
				await open(page, `/dev-kit/catalog/${id}`, mode);
				await expect(page.locator('[data-fixture]').first()).toBeVisible();
				await settle(page);
				await expect(page).toHaveScreenshot(`${id}-${size.width}-${mode}.png`, {
					fullPage: true,
					// A stuck action row would be drawn across a form's fields: see `unstuck.css`.
					stylePath: 'e2e/unstuck.css'
				});
				for (const o of await overlays(page)) {
					const trigger = await openOverlay(page, o);
					await expect(page).toHaveScreenshot(`${id}-${o.id}-open-${size.width}-${mode}.png`);
					await closeOverlay(page, trigger);
				}
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: ${id} ${mode}`, async ({ page, external }) => {
			void external;
			await open(page, `/dev-kit/catalog/${id}`, mode);
			await expect(page.locator('[data-fixture]').first()).toBeVisible();
			await settle(page);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
			for (const o of await overlays(page)) {
				const trigger = await openOverlay(page, o);
				// Every rule but `region`: the closed page above was audited with all of them. An open
				// tooltip is portalled to <body>, outside the landmarks, and is the trigger's
				// aria-describedby rather than page content of its own.
				const open = await new AxeBuilder({ page }).disableRules(['region']).analyze();
				expect(open.violations, `${id}/${o.id} open`).toEqual([]);
				await closeOverlay(page, trigger);
			}
		});
	}
}

for (const id of TREE) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`tree: ${id} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await open(page, `/dev-kit/catalog/${id}?view=tree`, mode);
				await expect(page.locator('[data-fixture]').first()).toBeVisible();
				await settle(page);
				// Today's baseline, under the same name: the tree draws the gallery exactly.
				await expect(page).toHaveScreenshot(`${id}-${size.width}-${mode}.png`, {
					fullPage: true,
					// A stuck action row would be drawn across a form's fields: see `unstuck.css`.
					stylePath: 'e2e/unstuck.css'
				});
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: tree ${id} ${mode}`, async ({ page, external }) => {
			void external;
			await open(page, `/dev-kit/catalog/${id}?view=tree`, mode);
			await expect(page.locator('[data-fixture]').first()).toBeVisible();
			await settle(page);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

/** Wait until no data table is still loading its first page (the loading fixture never finishes). */
async function settle(page: import('@playwright/test').Page) {
	await page.waitForFunction(() =>
		[...document.querySelectorAll('[data-fixture]')]
			.filter((s) => s.getAttribute('data-fixture') !== 'loading')
			.every((s) => !s.querySelector('table[aria-busy="true"]'))
	);
}

type Overlay = { id: string; opensOn: string };

/** The overlay fixtures on this gallery page, as the gallery marks them (`data-overlay`). */
async function overlays(page: import('@playwright/test').Page): Promise<Overlay[]> {
	return page.locator('[data-overlay]').evaluateAll((els) =>
		els.map((el) => ({ id: el.getAttribute('data-fixture') ?? '', opensOn: el.getAttribute('data-overlay') ?? 'press' }))
	);
}

/** Open one overlay fixture through its trigger, by keyboard: focus, then Enter unless focus alone opens it. */
async function openOverlay(page: import('@playwright/test').Page, o: Overlay) {
	const trigger = page.locator(`[data-fixture="${o.id}"] [data-overlay-trigger]`);
	await expect(trigger).toHaveCount(1);
	await expect(trigger).toHaveAttribute('data-state', 'closed');
	await trigger.scrollIntoViewIfNeeded();
	await trigger.focus();
	if (o.opensOn !== 'focus') await page.keyboard.press('Enter');
	await expect(trigger).toHaveAttribute('data-state', /open/);
	return trigger;
}

/** Close the open overlay with Escape; focus must be back on its trigger. */
async function closeOverlay(page: import('@playwright/test').Page, trigger: import('@playwright/test').Locator) {
	await page.keyboard.press('Escape');
	await expect(trigger).toHaveAttribute('data-state', 'closed');
	await expect(trigger).toBeFocused();
}

const grid = (page: import('@playwright/test').Page) => page.getByRole('grid', { name: 'سرنخ‌ها', exact: true });

test('data table: keyboard walk follows RTL and lands on controls', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/dev-kit/catalog/data-table', 'light');
	const g = grid(page);
	await expect(g.getByRole('row')).toHaveCount(9); // header + 8
	// one tab stop: the select-all checkbox in the header
	const selectAll = g.getByRole('checkbox', { name: 'انتخاب همهٔ ردیف‌های این صفحه' });
	await selectAll.focus();
	await expect(selectAll).toBeFocused();
	expect(await g.locator('[tabindex="0"]').count()).toBe(1);
	// RTL: ArrowLeft is the next column: «نام» (not sortable: the cell itself), then «شرکت» (its sort button)
	await page.keyboard.press('ArrowLeft');
	await expect(g.getByRole('columnheader', { name: 'نام' })).toBeFocused();
	await page.keyboard.press('ArrowLeft');
	await expect(g.getByRole('button', { name: 'شرکت', exact: true })).toBeFocused();
	await page.keyboard.press('ArrowRight');
	await expect(g.getByRole('columnheader', { name: 'نام' })).toBeFocused();
	// down into the first row: the masked name cell's reveal button
	await page.keyboard.press('ArrowDown');
	await expect(g.getByRole('button', { name: 'نمایش نام' }).first()).toBeFocused();
	await page.keyboard.press('ArrowLeft');
	const company = g.getByRole('gridcell', { name: 'آرین سازه', exact: true });
	await expect(company).toBeFocused();
	// End / Home within the row; Ctrl+End to the last cell
	await page.keyboard.press('End'); // the masked phone cell: its reveal button takes focus
	await expect(g.locator('[data-r="1"][data-c="7"]').getByRole('button', { name: 'نمایش تلفن' })).toBeFocused();
	await page.keyboard.press('Home');
	await expect(g.getByRole('checkbox', { name: /^انتخاب ردیف/ }).first()).toBeFocused();
	await page.keyboard.press('Space');
	await expect(g.getByRole('row').nth(1)).toHaveAttribute('aria-selected', 'true');
	await expect(page.getByText('۱ ردیف انتخاب شده')).toBeVisible();
	await page.keyboard.press('Control+End');
	await expect(g.locator('[data-r="8"][data-c="7"]').getByRole('button')).toBeFocused();
	// Tab leaves the grid in one step
	await page.keyboard.press('Tab');
	expect(await g.evaluate((t) => t.contains(document.activeElement))).toBe(false);
});

test('data table: masked cells never carry a value; reveal shows it', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit/catalog/data-table', 'light');
	const g = grid(page);
	const firstPhone = g.locator('[data-r="1"][data-label="تلفن"]');
	await expect(firstPhone).toHaveAttribute('data-state', 'masked');
	await expect(firstPhone).not.toContainText('۰۹۱۲');
	await expect(g.locator('[data-state="hidden"]')).toHaveCount(0); // hidden column starts hidden
	await firstPhone.getByRole('button', { name: 'نمایش تلفن' }).click();
	await expect(firstPhone).toContainText('۰۹۱۲۰۰۰101');
});

test('data table: sort, keyset paging and filter chips', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit/catalog/data-table', 'light');
	const g = grid(page);
	const firstCompany = g.locator('[data-r="1"][data-label="شرکت"]');
	await expect(firstCompany).toHaveText('آرین سازه');
	// next page and back replay the cursor
	await page.getByRole('button', { name: 'صفحهٔ بعد' }).first().click();
	await expect(page.getByText('صفحهٔ ۲').first()).toBeVisible();
	await expect(firstCompany).toHaveText('سپهر نو');
	await page.getByRole('button', { name: 'صفحهٔ قبل' }).first().click();
	await expect(firstCompany).toHaveText('آرین سازه');
	// sort by amount descending: the header cycles asc → desc
	const amount = g.getByRole('button', { name: 'مبلغ (ریال)', exact: true });
	await amount.click();
	await expect(g.getByRole('columnheader', { name: /مبلغ/ })).toHaveAttribute('aria-sort', 'ascending');
	await amount.click();
	await expect(g.getByRole('columnheader', { name: /مبلغ/ })).toHaveAttribute('aria-sort', 'descending');
	await expect(page.getByText('صفحهٔ ۱').first()).toBeVisible();
	// a typed filter: city contains «شیراز»
	const fixture = page.locator('[data-fixture="leads"]');
	await fixture.getByRole('button', { name: 'افزودن فیلتر' }).click();
	await fixture.getByRole('combobox', { name: 'ستون' }).click();
	await page.getByRole('option', { name: 'شهر' }).click();
	await fixture.getByRole('textbox', { name: 'مقدار' }).fill('شیراز');
	await fixture.getByRole('button', { name: 'افزودن', exact: true }).click();
	await expect(fixture.getByRole('button', { name: 'حذف فیلتر شهر شامل شیراز' })).toBeVisible();
	await expect(g.locator('[data-label="شهر"]')).toHaveText(['شیراز', 'شیراز', 'شیراز', 'شیراز']);
	await fixture.getByRole('button', { name: 'حذف فیلتر شهر شامل شیراز' }).click();
	await expect(g.getByRole('row')).toHaveCount(9);
});

test('data table: column picker hides and shows columns', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit/catalog/data-table', 'light');
	const fixture = page.locator('[data-fixture="leads"]');
	await fixture.getByRole('button', { name: 'ستون‌ها' }).click();
	await fixture.getByRole('checkbox', { name: 'شهر' }).uncheck();
	await expect(grid(page).getByRole('columnheader', { name: /شهر/ })).toHaveCount(0);
	await fixture.getByRole('checkbox', { name: 'توکن' }).check();
	await expect(grid(page).locator('[data-state="hidden"]').first()).toHaveText('نمایش داده نمی‌شود');
});

test('data table: rows are cards on phones; first column sticks on desktop', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await open(page, '/dev-kit/catalog/data-table', 'light');
	const row = grid(page).getByRole('row').nth(1);
	const box = (await row.boundingBox())!;
	expect(box.height).toBeGreaterThan(200); // a card, label/value per line
	await page.setViewportSize({ width: 1280, height: 860 });
	const first = grid(page).locator('[data-r="1"][data-c="1"]');
	await expect(first).toHaveCSS('position', 'sticky');
});

test('charts: keyboard exploration announces values; data table toggle', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit/catalog/line-chart', 'light');
	const plot = page.getByRole('group', { name: /^بازدید روزانه/ });
	await plot.focus();
	await page.keyboard.press('ArrowRight'); // time runs left to right even in RTL; Right moves forward
	await page.keyboard.press('ArrowRight');
	await expect(page.locator('[aria-live="polite"]').filter({ hasText: 'بازدیدکننده ۹۸' })).toHaveCount(1);
	await page.keyboard.press('End');
	await expect(page.locator('[aria-live="polite"]').filter({ hasText: 'بازدیدکننده ۲۱۴' })).toHaveCount(1);
	const toggle = page.locator('[data-fixture="two-series"]').getByRole('button', { name: /جدول داده$/ });
	await toggle.click();
	await expect(toggle).toHaveAttribute('aria-expanded', 'true');
	await expect(page.getByRole('table', { name: 'بازدید روزانه' }).getByRole('row')).toHaveCount(15);
});

test('iran map: provinces are shaded from the ranking', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit/catalog/iran-map', 'light');
	const map = page.locator('[data-fixture="visitors"]');
	await expect(map.locator('path[data-code]')).toHaveCount(31);
	await expect(map.locator('path[data-code="IR-23"]')).toHaveAttribute('data-step', '4');
	await expect(map.locator('path[data-code="IR-19"]')).toHaveAttribute('data-step', '-1');
	await map.getByRole('group').focus();
	await page.keyboard.press('ArrowDown');
	await expect(map.locator('[aria-live="polite"]')).toHaveText('تهران: ۱٬۴۵۰');
});

test('world map: countries are shaded and the tooltip shows the number', async ({ page, external }) => {
	void external;
	await open(page, '/dev-kit/catalog/world-map', 'light');
	const map = page.locator('[data-fixture="visits"]');
	await expect(map.locator('path[data-code="IR"]')).toHaveAttribute('data-step', '4');
	await expect(map.locator('path[data-code="BR"]')).toHaveAttribute('data-step', '-1');
	await map.locator('path[data-code="IR"]').hover();
	await expect(map.locator('.tip')).toContainText('۱٬۹۸۰');
	await map.locator('path[data-code="BR"]').hover();
	await expect(map.locator('.tip')).toContainText('بدون داده');
});

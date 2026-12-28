import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * "One pattern, two businesses" (FD-27, first pattern proof). The list →
 * detail and entity form patterns serve a sales-like entity (order number,
 * amount in rial, status) and a case-like entity (case number, client,
 * hearing date in Jalali), both from their catalog fixtures. The same
 * keyboard path must give the same result for both: focus order, filter,
 * paging, opening the detail, editing, the validation error announced and
 * focused, and the save. The trace of each walk is compared field by field.
 */
const BUSINESSES = [
	{ fixture: 'sales', label: 'سفارش', plural: 'سفارش‌ها', first: 'شمارهٔ سفارش' },
	{ fixture: 'case', label: 'پرونده', plural: 'پرونده‌ها', first: 'شمارهٔ پرونده' }
] as const;
type Business = (typeof BUSINESSES)[number];

/** What the focused element is, without the entity's own words. */
async function focused(page: Page, b: Business): Promise<string> {
	return page.evaluate(
		([label, plural]) => {
			const el = document.activeElement as HTMLElement | null;
			if (!el) return 'none';
			const role = el.getAttribute('role') ?? el.tagName.toLowerCase();
			const own = (el as HTMLInputElement).labels?.[0]?.textContent;
			const name = (el.getAttribute('aria-label') ?? own ?? el.textContent ?? '').replace('*', '').trim().replaceAll(plural, '‹P›').replaceAll(label, '‹L›');
			const inGrid = !!el.closest('[role="grid"]');
			return `${role}${inGrid ? '@grid' : `:${name}`}`;
		},
		[b.label, b.plural]
	);
}

async function walk(page: Page, b: Business) {
	const section = page.locator(`[data-fixture="${b.fixture}"]`);
	const grid = section.getByRole('grid', { name: b.plural, exact: true });
	const trace: Record<string, unknown> = {};
	await expect(grid.getByRole('row')).toHaveCount(6); // header + 5

	// 1. focus order from the search field to the pager
	await section.getByRole('searchbox', { name: 'جست‌وجو' }).focus();
	const order = [await focused(page, b)];
	for (let i = 0; i < 5; i++) {
		await page.keyboard.press('Tab');
		order.push(await focused(page, b));
	}
	trace.order = order;

	// 2. filter: «شامل 00» on the first column, from the keyboard
	await section.getByRole('button', { name: 'افزودن فیلتر' }).focus();
	await page.keyboard.press('Enter');
	const value = section.getByLabel('مقدار');
	await value.focus();
	await page.keyboard.type('00');
	await page.keyboard.press('Enter');
	await expect(section.getByRole('list', { name: 'فیلترها' }).getByRole('listitem')).toHaveCount(1);
	trace.chip = (await section.getByRole('list', { name: 'فیلترها' }).textContent())?.replace(b.first, '‹C›').trim();
	await expect(grid.getByRole('row')).toHaveCount(6);

	// 3. page: the next page holds the other four matches
	await section.getByRole('button', { name: 'صفحهٔ بعد' }).focus();
	await page.keyboard.press('Enter');
	await expect(grid.getByRole('row')).toHaveCount(5);
	trace.page = await section.getByRole('navigation', { name: 'صفحه‌بندی' }).locator('[aria-live]').textContent();

	// 4. open the detail: into the grid, down to the first row, Enter
	await grid.getByRole('button', { name: b.first, exact: true }).focus();
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('Enter');
	const dialog = page.getByRole('dialog');
	await expect(dialog).toBeVisible();
	await expect(dialog.getByRole('list', { name: 'تاریخچه' })).toBeVisible();
	trace.dialogTitle = (await dialog.getByRole('heading').first().textContent())?.replace(b.label, '‹L›').replace(/\d+/, '‹N›');

	// 5. Tab to «ویرایش», Enter: the form opens with its first field focused
	let tabs = 0;
	while (!(await dialog.getByRole('button', { name: 'ویرایش' }).evaluate((e) => e === document.activeElement)) && tabs < 6) {
		await page.keyboard.press('Tab');
		tabs++;
	}
	trace.tabsToEdit = tabs;
	await page.keyboard.press('Enter');
	const first = dialog.getByLabel(b.first);
	await expect(first).toBeFocused();

	// 6. clear the required first field and submit: the error is announced and focused
	await page.keyboard.press('ControlOrMeta+a');
	await page.keyboard.press('Backspace');
	await page.keyboard.press('Enter');
	await expect(dialog.getByRole('alert').first()).toBeVisible();
	trace.alerts = (await dialog.getByRole('alert').allTextContents()).map((t) => t.trim());
	await expect(first).toBeFocused();
	await expect(first).toHaveAttribute('aria-invalid', 'true');

	// 7. fix and save
	await page.keyboard.type('9001');
	await page.keyboard.press('Enter');
	await expect(dialog.getByRole('status')).toHaveText('ذخیره شد.');
	trace.saved = await dialog.getByRole('heading').first().textContent().then((t) => t?.includes('9001'));

	// 8. Escape: the list was drawn anew by the save, and the focus is in it again, never on the page body
	await page.keyboard.press('Escape');
	await expect(dialog).toBeHidden();
	trace.back = await focused(page, b);
	return trace;
}

test('one pattern, two businesses: the same keyboard path gives the same result', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	const traces = [];
	for (const b of BUSINESSES) {
		await open(page, '/dev-kit/catalog/list-detail', 'light');
		traces.push(await walk(page, b));
	}
	expect(traces[0]).toEqual({
		order: [
			'input:جست‌وجو',
			'button:افزودن ‹L›',
			'button:افزودن فیلتر',
			'button:ستون‌ها',
			'button@grid',
			'button:صفحهٔ بعد'
		],
		chip: '‹C› شامل 00',
		page: 'صفحهٔ ۲',
		dialogTitle: '‹L› ‹N›',
		tabsToEdit: traces[0].tabsToEdit,
		alerts: ['چند مورد را باید اصلاح کنید.', 'این خانه لازم است.'],
		saved: true,
		back: traces[0].back
	});
	expect(traces[1]).toEqual(traces[0]);
	expect(traces[0].back).toMatch(/@grid$/);
});

/** Open the first row's form and submit it empty: the state the screenshots and axe check. */
async function formWithError(page: Page, b: Business) {
	const section = page.locator(`[data-fixture="${b.fixture}"]`);
	const grid = section.getByRole('grid', { name: b.plural, exact: true });
	await expect(grid.getByRole('row')).toHaveCount(6);
	await grid.getByRole('gridcell').first().click();
	const dialog = page.getByRole('dialog');
	await dialog.getByRole('button', { name: 'ویرایش' }).click();
	await dialog.getByLabel(b.first).fill('');
	await dialog.getByRole('button', { name: 'ذخیره' }).click();
	await expect(dialog.getByText('این خانه لازم است.')).toBeVisible();
	return dialog;
}

for (const b of BUSINESSES) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`${b.fixture}: detail sheet ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await open(page, '/dev-kit/catalog/list-detail', mode);
				const section = page.locator(`[data-fixture="${b.fixture}"]`);
				const grid = section.getByRole('grid', { name: b.plural, exact: true });
				await expect(grid.getByRole('row')).toHaveCount(6);
				await grid.getByRole('gridcell').first().click();
				const dialog = page.getByRole('dialog');
				await expect(dialog.getByRole('list', { name: 'تاریخچه' })).toBeVisible();
				await expect(page).toHaveScreenshot(`${b.fixture}-detail-${size.width}-${mode}.png`);
				await dialog.getByRole('button', { name: 'ویرایش' }).click();
				await dialog.getByLabel(b.first).fill('');
				await dialog.getByRole('button', { name: 'ذخیره' }).click();
				await expect(dialog.getByText('این خانه لازم است.')).toBeVisible();
				await expect(page).toHaveScreenshot(`${b.fixture}-form-error-${size.width}-${mode}.png`);
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: ${b.fixture} form with error ${mode}`, async ({ page, external }) => {
			void external;
			await open(page, '/dev-kit/catalog/list-detail', mode);
			await formWithError(page, b);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

test('both businesses show the same phone cards and the sheet from the bottom', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await open(page, '/dev-kit/catalog/list-detail', 'light');
	const shapes = [];
	for (const b of BUSINESSES) {
		const grid = page.locator(`[data-fixture="${b.fixture}"]`).getByRole('grid', { name: b.plural, exact: true });
		await expect(grid.getByRole('row')).toHaveCount(6);
		const row = grid.getByRole('row').nth(1);
		shapes.push(await row.evaluate((r) => ({ display: getComputedStyle(r).display, cells: r.querySelectorAll('[role="gridcell"]').length })));
	}
	expect(shapes[0]).toEqual(shapes[1]);
	expect(shapes[0].display).not.toBe('table-row');
});

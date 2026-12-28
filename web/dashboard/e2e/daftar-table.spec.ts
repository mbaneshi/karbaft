import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * The Daftar table screen (`/daftar/t/<table>`): screenshotted at 360/1280 ×
 * light/dark, axe clean, and a row opened in the sheet from the keyboard.
 * The baselines were made by the route as it stood before UI primitives
 * stage 6b-2, so they hold both of its drawings (the route's own markup and
 * its screen document). The API is mocked here, on top of `fixtures.ts`.
 */
const col = (name: string, over: Record<string, unknown> = {}) => ({
	name,
	label: null,
	sql_type: 'TEXT',
	kind: 'text',
	nullable: true,
	primary_key: false,
	mask: 'visible',
	sortable: true,
	foreign_key: null,
	...over
});

const NOTE = {
	name: 'note',
	label: 'یادداشت‌ها',
	class: 'entity',
	entity_type: 'note',
	editable: true,
	owner_screen: '/e/note',
	rows: 3,
	columns: [
		col('id', { primary_key: true }),
		col('version', { kind: 'integer', sql_type: 'INTEGER' }),
		col('data.title', { label: 'عنوان', sql_type: 'JSON' }),
		col('data.phone', { label: 'تلفن', sql_type: 'JSON', mask: 'masked', sortable: false })
	]
};
const USERS = {
	name: 'users',
	label: null,
	class: 'personal',
	entity_type: null,
	editable: false,
	owner_screen: '/account',
	rows: 2,
	columns: [col('id', { primary_key: true }), col('username', { mask: 'masked', sortable: false })]
};

const row = (key: string, version: number, title: string) => ({
	key,
	version,
	cells: {
		id: { state: 'value', value: key },
		version: { state: 'value', value: version },
		'data.title': { state: 'value', value: title },
		'data.phone': { state: 'masked' }
	}
});
const ROWS = [row('n1', 2, 'خرید کاغذ و جوهر'), row('n2', 1, 'تماس با حسابدار'), row('n3', 4, 'نوبت سرویس دستگاه')];

/** The record Definition of `note`, as `GET /v1/modules` serves an entity. */
const MODULES = [
	{
		id: 'notes',
		version: '1',
		label: 'یادداشت',
		enabled: true,
		reason: null,
		settings: [],
		entities: [
			{
				kind: 'record',
				type: 'note',
				version: 1,
				label: 'یادداشت',
				hint: '',
				description: '',
				label_plural: 'یادداشت‌ها',
				title_field: 'title',
				schema: {
					type: 'object',
					required: ['title'],
					properties: { title: { type: 'string', 'x-label': 'عنوان' }, phone: { type: 'string', 'x-label': 'تلفن' } }
				}
			}
		]
	}
];

const ROWS_PATH = '/v1/daftar/tables/note/rows';

async function mock(page: Page) {
	await page.route('**/v1/modules', (route) => route.fulfill({ json: MODULES }));
	await page.route('**/v1/daftar/**', (route) => {
		const path = new URL(route.request().url()).pathname;
		if (path === '/v1/daftar/tables') return route.fulfill({ json: { tables: [NOTE, USERS] } });
		if (path === ROWS_PATH) return route.fulfill({ json: { columns: NOTE.columns.map((c) => c.name), rows: ROWS, next: null } });
		if (path.startsWith(`${ROWS_PATH}/`)) {
			const [key, rest] = path.slice(ROWS_PATH.length + 1).split('/');
			const found = ROWS.find((r) => r.key === key);
			if (found && rest === undefined) return route.fulfill({ json: found });
			if (found && rest === 'history')
				return route.fulfill({
					json: { items: [{ version: 1, at: '2026-12-01T08:00:00Z', actor: 'admin', event: 'created', event_seq: 12, cells: found.cells }] }
				});
		}
		return route.fulfill({ status: 404, json: { title: 'x', detail: path } });
	});
}

const grid = (page: Page) => page.getByRole('grid', { name: 'یادداشت‌ها', exact: true });

/** Wait until the table has loaded its three rows and nothing is busy. */
async function settle(page: Page) {
	await expect(grid(page).getByRole('row')).toHaveCount(4); // header + 3
	await page.waitForFunction(() => !document.querySelector('[aria-busy="true"]'));
}

for (const size of SIZES) {
	for (const mode of MODES) {
		test(`daftar table ${size.width} ${mode}`, async ({ page, external }) => {
			void external;
			await mock(page);
			await page.setViewportSize(size);
			await open(page, '/daftar/t/note', mode);
			await settle(page);
			await expect(page).toHaveScreenshot(`daftar-table-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}

for (const mode of MODES) {
	test(`axe: daftar table ${mode}`, async ({ page, external }) => {
		void external;
		await mock(page);
		await open(page, '/daftar/t/note', mode);
		await settle(page);
		for (const size of SIZES) {
			await page.setViewportSize(size);
			expect((await new AxeBuilder({ page }).analyze()).violations, `${size.width} px`).toEqual([]);
		}
	});
}

for (const mode of MODES) {
	test(`axe: daftar query result ${mode}`, async ({ page, external }) => {
		void external;
		await mock(page);
		await page.route('**/v1/daftar/query', (route) =>
			route.fulfill({ json: { columns: ['title', 'n'], rows: [['یادداشت نمونه', 1], ['یادداشت دوم', 2]], truncated: false, elapsed_ms: 3, event_seq: 12 } })
		);
		await open(page, '/daftar/query', mode);
		await page.locator('#daftar-sql').fill('select title, 1 as n from note');
		await page.locator('form.box button[type="submit"]').click();
		await expect(page.getByRole('gridcell', { name: 'یادداشت نمونه' })).toBeVisible();
		for (const size of SIZES) {
			await page.setViewportSize(size);
			expect((await new AxeBuilder({ page }).analyze()).violations, `${size.width} px`).toEqual([]);
		}
	});
}

test('daftar table: a row opens in the sheet from the keyboard', async ({ page, external }) => {
	void external;
	await mock(page);
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/daftar/t/note', 'light');
	await settle(page);
	// into the grid by its first column's header, down to the first row, Enter
	await grid(page).getByRole('button', { name: 'id', exact: true }).focus();
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('Enter');
	const dialog = page.getByRole('dialog');
	await expect(dialog).toBeVisible();
	await expect(dialog.getByRole('heading').first()).toContainText('خرید کاغذ و جوهر');
	await expect(dialog.getByRole('list', { name: 'تاریخچه' })).toBeVisible();
	await expect(dialog.getByRole('button', { name: 'ویرایش' })).toBeVisible();
	await expect(dialog.getByRole('button', { name: 'نمایش تلفن' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(dialog).toBeHidden();
	await expect(page.getByRole('button', { name: 'خروجی CSV' })).toBeVisible();
});

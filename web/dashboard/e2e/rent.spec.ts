import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * The rent module's month screen, with made-up names: who owes, «پرداخت شد»,
 * and «یادآوری» only where there is a number. 360/1280 × light/dark, axe
 * clean. The API is mocked here.
 */
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });
const names = ['مستأجر ساختگی الف', 'مستأجر ساختگی ب', 'مستأجر ساختگی پ'];
const owing = names.map((tenant_name, i) => ({
	lease: `l${i + 1}`,
	unit: `u${i + 1}`,
	unit_label: String(i + 1),
	tenant_name,
	has_phone: i !== 2,
	owed_rial: 85_000_000,
	reminded_at: i === 1 ? '2026-12-03T08:00:00Z' : null
}));

async function show(page: Page, mode: (typeof MODES)[number]) {
	await page.route('**/v1/entities/**', (route) => {
		const items = new URL(route.request().url()).pathname.includes('charges_building')
			? [row('b1', { title: 'ساختمان نمونه' })]
			: [1, 2, 3].map((n) => row(`u${n}`, { label: String(n), building: 'b1' }));
		return route.fulfill({ json: { items } });
	});
	await page.route('**/v1/commands/**', (route) => {
		const name = route.request().url().split('/').pop();
		if (name === 'charges.leases.ending') return route.fulfill({ json: { leases: [] } });
		if (name === 'charges.expense.list') return route.fulfill({ json: { total_rial: 0, expenses: [] } });
		return route.fulfill({
			json: { month: '1405-09', posted: false, expected_rial: 255_000_000, received_rial: 0, owed_rial: 255_000_000, owing }
		});
	});
	await open(page, '/charges', mode);
	await page.getByText(names[0]).waitFor();
}

for (const size of SIZES) {
	for (const mode of MODES) {
		test(`rent month ${size.width} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize(size);
			await show(page, mode);
			await expect(page).toHaveScreenshot(`rent-month-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}

for (const mode of MODES) {
	test(`axe: rent month and payment ${mode}`, async ({ page, external }) => {
		void external;
		await show(page, mode);
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		await page.getByRole('button', { name: 'پرداخت شد' }).first().click();
		await page.getByRole('dialog').waitFor();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}

for (const mode of MODES) {
	test(`axe: rent setup with a pasted table ${mode}`, async ({ page, external }) => {
		void external;
		await page.route('**/v1/entities/**', (route) => route.fulfill({ json: { items: [row('b1', { title: 'ساختمان نمونه' })] } }));
		await page.setViewportSize(SIZES[0]);
		await open(page, '/charges/setup', mode);
		await page.getByLabel('جدول').fill('1, مستأجر ساختگی, , 8500000, 1405/01/01\n2, , , 100, 1405/01/01');
		await page.getByText('نام خالی است.').waitFor();
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}

test('rent guide 360 light', async ({ page, external }) => {
	void external;
	await page.setViewportSize(SIZES[0]);
	await open(page, '/guide/rent', 'light');
	await expect(page).toHaveScreenshot('rent-guide-360-light.png', { fullPage: true });
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});

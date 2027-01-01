import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { MONEY } from '$lib/messages/money';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import DataTable from './DataTable.svelte';
import type { TableColumn } from './table';

/** The site's currency is asked apart from the rows and may come after them, or never. */
describe('money in the table', () => {
	afterEach(() => {
		cleanup();
		session.currency = '';
	});

	it.each([
		['as pages say it', 'money', 'IRR', () => showAmount(1_250_000, 'IRR', 'toman')],
		["as a record's form takes it", 'money-form', 'IRR', () => showAmount(1_250_000, 'IRR', 'rial')],
		['of another currency', 'money-form', 'EUR', () => showAmount(1_250_000, 'EUR')]
	] as const)('%s is written when the currency is known, and is unknown until then', async (_name, kind, currency, amount) => {
		session.currency = '';
		const columns: TableColumn[] = [{ key: 'name', label: 'نام', kind: 'text' }, { key: 'price', label: 'قیمت', kind }];
		const cells = { name: { state: 'value' as const, value: 'الف' }, price: { state: 'value' as const, value: 1_250_000 } };
		render(DataTable, { label: 'فهرست', columns, tools: false, load: async () => ({ rows: [{ key: 'a', version: 1, cells }], next: null }) });
		await screen.findByText('الف');
		expect(screen.getByText(MONEY.unknown)).toBeTruthy();
		expect(screen.getByRole('grid').textContent).not.toMatch(/[0-9۰-۹]/);
		session.currency = currency;
		await waitFor(() => expect(screen.queryByText(MONEY.unknown)).toBeNull());
		expect(screen.getByRole('grid').textContent).toContain(amount());
	});
});

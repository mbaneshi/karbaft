import { render, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { KIT_DATA } from '$lib/messages/kit-data';
import ReportPanel from '../patterns/ReportPanel.svelte';
import { TABLE_ROWS, type TableData } from '../patterns/ReportPanel.data';

const row = (key: string, a: number | null, b: number | null = 0) => ({ key, label: key, values: { a, b } });
const table = (rows: TableData['rows']): TableData => ({ shape: 'table', keyLabel: 'روز', measures: [{ key: 'a', label: 'الف' }, { key: 'b', label: 'ب' }], rows });
const cells = () => screen.getAllByRole('row').slice(1).map((r) => [within(r).getByRole('rowheader').textContent, ...within(r).getAllByRole('cell').map((c) => c.textContent)]);

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;
afterEach(() => vi.restoreAllMocks());

describe('report panel: rows with an order of their own', () => {
	it('draws all of them as given, with heads and no tools', () => {
		const rows = Array.from({ length: 14 }, (_, i) => row(`d${i}`, i % 3));
		render(ReportPanel, { title: 'روزها', data: table(rows) });
		expect(screen.getByRole('table', { name: 'روزها' })).toBeInTheDocument();
		expect(screen.getAllByRole('columnheader').map((h) => h.textContent)).toEqual(['روز', 'الف', 'ب']);
		expect(cells().map((c) => c[0])).toEqual(rows.map((r) => r.key));
		expect(screen.queryByRole('button')).toBeNull();
	});

	it('zero is zero and a missing number is unknown', () => {
		render(ReportPanel, { title: 'x', data: table([row('a', 0, null)]) });
		expect(cells()).toEqual([['a', '۰', KIT_DATA.unknown]]);
	});

	it('rows of zeros are rows, not an empty report; no rows is empty', () => {
		const first = render(ReportPanel, { title: 'x', data: table([row('a', 0)]), emptyTitle: 'خالی' });
		expect(screen.queryByText('خالی')).toBeNull();
		first.unmount();
		render(ReportPanel, { title: 'x', data: table([]), emptyTitle: 'خالی' });
		// One line where a few rows would stand, not the box of an empty report.
		expect(screen.getByText('خالی').tagName).toBe('P');
		expect(screen.queryByRole('table')).toBeNull();
	});

	it('too many rows is an error where it is built, not a cut', () => {
		const many = (n: number) => table(Array.from({ length: n }, (_, i) => row(`${i}`, 1)));
		expect(() => render(ReportPanel, { title: 'x', data: many(TABLE_ROWS + 1) })).toThrow(/51 rows/);
		render(ReportPanel, { title: 'x', data: many(TABLE_ROWS) });
		expect(cells()).toHaveLength(TABLE_ROWS);
	});
});

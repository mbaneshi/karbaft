/**
 * A list held in memory, served as pages: sort, typed filters, search,
 * column projection and an opaque offset cursor. Used where all rows are
 * already in the browser (the query box's result, pattern fixtures).
 */
import type { Filter, Row } from '$lib/api/daftar';
import type { TablePage, TableQuery } from '../data/table';
import { latinDigits } from '../digits';

function value(r: Row, col: string): unknown {
	const c = r.cells[col];
	return c?.state === 'value' ? c.value : undefined;
}

export function matches(r: Row, f: Filter): boolean {
	const c = r.cells[f.column];
	const v = c?.state === 'value' ? c.value : undefined;
	const isNull = c?.state === 'value' && v === null;
	switch (f.op) {
		case 'is_null':
			return isNull;
		case 'not_null':
			return !isNull;
		case 'contains':
			return v !== null && v !== undefined && latinDigits(String(v)).includes(latinDigits(String(f.value)));
		case 'eq':
			return v === f.value;
		case 'ne':
			return v !== f.value;
		case 'lt':
			return (v as number) < (f.value as number);
		case 'lte':
			return (v as number) <= (f.value as number);
		case 'gt':
			return (v as number) > (f.value as number);
		case 'gte':
			return (v as number) >= (f.value as number);
	}
}

function compare(a: unknown, b: unknown): number {
	if (a === b) return 0;
	if (a === null || a === undefined) return -1;
	if (b === null || b === undefined) return 1;
	if (typeof a === 'number' && typeof b === 'number') return a - b;
	return String(a).localeCompare(String(b), 'fa');
}

/** Rows matching the query, sorted, before paging. */
export function select(rows: Row[], q: Pick<TableQuery, 'sort' | 'desc' | 'filters'>, search = ''): Row[] {
	const s = latinDigits(search.trim()).toLowerCase();
	const list = rows.filter(
		(r) =>
			q.filters.every((f) => matches(r, f)) &&
			(!s ||
				Object.values(r.cells).some(
					(c) => c.state === 'value' && c.value !== null && latinDigits(String(c.value)).toLowerCase().includes(s)
				))
	);
	if (q.sort) {
		const col = q.sort;
		list.sort((a, b) => (q.desc ? -1 : 1) * compare(value(a, col), value(b, col)));
	}
	return list;
}

/** One page: `after` is the offset as text, opaque to the table. */
export function page(rows: Row[], q: TableQuery, search = ''): TablePage {
	const list = select(rows, q, search);
	const from = q.after ? Number(q.after) || 0 : 0;
	const slice = list.slice(from, from + q.limit).map((r) => ({
		...r,
		cells: q.columns.length ? Object.fromEntries(Object.entries(r.cells).filter(([k]) => q.columns.includes(k))) : r.cells
	}));
	return { rows: slice, next: from + q.limit < list.length ? String(from + q.limit) : null };
}

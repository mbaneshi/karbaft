/**
 * The data table's contract, aligned with Daftar's browse API
 * (`$lib/api/daftar`): rows carry `Cell`s (masked and hidden cells have no
 * value), paging is keyset with an opaque cursor in and out, filters are
 * typed `Filter`s.
 */
import type { BrowseQuery, Column, ColumnKind, Filter, FilterOp, Mask, Row } from '$lib/api/daftar';
import { KIT_DATA } from '$lib/messages/kit-data';
import { parseNumber } from '../digits';
import { valueText } from './format';
import { choicesOf, type Show } from './kinds';

export interface TableColumn {
	key: string;
	label: string;
	kind: ColumnKind;
	sortable?: boolean;
	/** The column's mask from the catalogue; masked and hidden columns are never sorted or filtered by value. */
	mask?: Mask;
	/** A column kind (kinds.ts): a picture, money, a referenced title, a named yes or no. */
	show?: Show;
	/** The only operators this column's loader takes; absent: what its kind allows. */
	ops?: FilterOp[];
}

/** What the table asks its loader for. `after` is the previous page's `next`, untouched. */
export interface TableQuery {
	after?: string;
	limit: number;
	sort?: string;
	desc?: boolean;
	filters: Filter[];
	columns: string[];
	/** Ask the loader how many rows there are, if it can say. */
	count?: boolean;
}

export interface TablePage {
	rows: Row[];
	/** Opaque cursor for the next page; null on the last page. */
	next: string | null;
	/** Only when asked: the rows that match, and all there are. */
	count?: number;
	total?: number;
}

export type Loader = (q: TableQuery) => Promise<TablePage>;

/** Daftar catalogue columns as table columns (label falls back to the column name). */
export function fromDaftar(columns: Column[]): TableColumn[] {
	return columns.map((c) => ({
		key: c.name,
		label: c.label ?? c.name,
		kind: c.kind,
		sortable: c.sortable && c.mask === 'visible',
		mask: c.mask
	}));
}

/** A table query as Daftar's `BrowseQuery` (filters JSON-encoded, columns comma-separated). */
export function toBrowseQuery(q: TableQuery): BrowseQuery {
	return {
		after: q.after,
		limit: q.limit,
		sort: q.sort,
		desc: q.sort ? !!q.desc : undefined,
		filters: q.filters.length ? JSON.stringify(q.filters) : undefined,
		columns: q.columns.length ? q.columns.join(',') : undefined
	};
}

const NULLS: FilterOp[] = ['is_null', 'not_null'];

/** The filter operators that make sense for a column. Masked columns only test for empty. */
export function opsFor(col: TableColumn): FilterOp[] {
	if (col.ops) return col.ops;
	if (col.mask && col.mask !== 'visible') return NULLS;
	if (col.show?.as === 'image') return NULLS;
	if (col.show?.as === 'reference') return ['eq', 'ne', ...NULLS];
	switch (col.kind) {
		case 'integer':
		case 'real':
		case 'datetime':
			return ['eq', 'ne', 'lt', 'lte', 'gt', 'gte', ...NULLS];
		case 'boolean':
			return ['eq', ...NULLS];
		case 'blob':
			return NULLS;
		default:
			return ['contains', 'eq', 'ne', ...NULLS];
	}
}

export const needsValue = (op: FilterOp) => !NULLS.includes(op);

/** A typed filter value from what was entered; undefined when it does not parse. */
export function parseFilterValue(kind: ColumnKind, raw: string | number | boolean | null): unknown {
	if (raw === null || raw === '') return undefined;
	switch (kind) {
		case 'integer': {
			const n = typeof raw === 'number' ? raw : parseNumber(String(raw));
			return n === null || !Number.isInteger(n) ? undefined : n;
		}
		case 'real': {
			const n = typeof raw === 'number' ? raw : parseNumber(String(raw));
			return n === null ? undefined : n;
		}
		case 'boolean':
			return raw === true || raw === 'true' ? true : raw === false || raw === 'false' ? false : undefined;
		default:
			return String(raw);
	}
}

/** «شهر شامل تهران» */
export function filterText(f: Filter, col: TableColumn | undefined): string {
	const op = KIT_DATA.ops[f.op];
	const name = col?.label ?? f.column;
	if (!needsValue(f.op)) return `${name} ${op}`;
	const choice = choicesOf(col)?.find((c) => c.value === String(f.value));
	return `${name} ${op} ${choice?.label ?? valueText(f.value, col?.kind ?? 'text')}`;
}

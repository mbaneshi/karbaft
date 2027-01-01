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

/** The columns a table starts with: those neither hidden by the server nor folded; the first one where that leaves none. */
export function startsWith(columns: TableColumn[]): string[] {
	const seen = columns.filter((c) => c.mask !== 'hidden');
	const open = seen.filter((c) => !c.folded);
	return (open.length ? open : seen.slice(0, 1)).map((c) => c.key);
}

export interface TableColumn {
	key: string;
	label: string;
	kind: ColumnKind;
	sortable?: boolean;
	/** False where the read cannot filter by it: the table then does not offer to. */
	filterable?: boolean;
	/** Starts closed: the person opens it under «columns». For a number to call and for long text, which a list does not lay open. */
	folded?: boolean;
	/** Words that are one value (a written day): a table that breaks lines keeps this one whole. */
	whole?: boolean;
	/** The column's mask from the catalogue; masked and hidden columns are never sorted or filtered by value. */
	mask?: Mask;
}

/** What the table asks its loader for. `after` is the previous page's `next`, untouched. */
export interface TableQuery {
	after?: string;
	limit: number;
	sort?: string;
	desc?: boolean;
	filters: Filter[];
	columns: string[];
}

export interface TablePage {
	rows: Row[];
	/** Opaque cursor for the next page; null on the last page. */
	next: string | null;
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
	if (col.mask && col.mask !== 'visible') return NULLS;
	switch (col.kind) {
		case 'integer':
		case 'real':
		case 'datetime':
			return ['eq', 'ne', 'lt', 'lte', 'gt', 'gte', ...NULLS];
		case 'boolean':
			return ['eq', ...NULLS];
		case 'blob':
		// What is typed would be in one unit and what is stored in another.
		case 'money':
		case 'money-form':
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
	return `${name} ${op} ${valueText(f.value, col?.kind ?? 'text')}`;
}

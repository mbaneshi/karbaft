/**
 * Daftar, the data dashboard: the API contract and its calls. Mirrors
 * `crates/server/src/api/daftar.rs`. Signed-in, relative to the origin:
 *
 * - `GET  /v1/daftar/tables` → `Catalogue`
 * - `GET  /v1/daftar/tables/{table}/rows` (`BrowseQuery`) → `BrowsePage`
 * - `GET  /v1/daftar/tables/{table}/rows/{key}` → `Row`
 * - `GET  /v1/daftar/tables/{table}/rows/{key}/history` → `RowHistory`
 * - `POST /v1/daftar/reveal` (`RevealRequest`) → `RevealResponse` — `data:reveal`
 * - `POST /v1/daftar/export` (`ExportRequest`) → `text/csv` — `data:export`
 * - `POST /v1/daftar/query` (`QueryRequest`) → `QueryResponse` — `data:query`
 *
 * Edits go through the entities' own commands, never through Daftar.
 */

import { Problem, request } from './core';

export const DAFTAR_PATHS = {
	tables: '/v1/daftar/tables',
	rows: (table: string) => `/v1/daftar/tables/${encodeURIComponent(table)}/rows`,
	row: (table: string, key: string) =>
		`/v1/daftar/tables/${encodeURIComponent(table)}/rows/${encodeURIComponent(key)}`,
	history: (table: string, key: string) =>
		`/v1/daftar/tables/${encodeURIComponent(table)}/rows/${encodeURIComponent(key)}/history`,
	reveal: '/v1/daftar/reveal',
	export: '/v1/daftar/export',
	query: '/v1/daftar/query'
} as const;

export const PERM_REVEAL = 'data:reveal';
export const PERM_EXPORT = 'data:export';
export const PERM_QUERY = 'data:query';
export const QUERY_TIMEOUT_MS = 2000;
export const QUERY_ROW_CAP = 1000;
export const DEFAULT_PAGE = 50;
export const MAX_PAGE = 200;

export type TableClass = 'entity' | 'infrastructure' | 'personal';
export type Mask = 'visible' | 'masked' | 'hidden';
/**
 * `money` and `money-form` are the dashboard's own, never the server's: the
 * cell holds the stored whole number and is written where it is drawn, for the
 * site's currency may come after the rows. `money` as pages say it (toman on a
 * rial site), `money-form` as the record's form takes it (rial).
 */
export type ColumnKind = 'text' | 'integer' | 'real' | 'boolean' | 'datetime' | 'json' | 'blob' | 'money' | 'money-form';

export interface ForeignKey {
	table: string;
	column: string;
}

export interface Column {
	name: string;
	label: string | null;
	sql_type: string;
	kind: ColumnKind;
	nullable: boolean;
	primary_key: boolean;
	mask: Mask;
	sortable: boolean;
	foreign_key: ForeignKey | null;
}

export interface Table {
	name: string;
	label: string | null;
	class: TableClass;
	entity_type: string | null;
	/** An entity's own one-line description (`x-description`). */
	text?: string;
	editable: boolean;
	owner_screen: string | null;
	rows: number | null;
	columns: Column[];
}

export interface Catalogue {
	tables: Table[];
}

/** Masked and hidden cells never carry the value. */
export type Cell = { state: 'value'; value: unknown } | { state: 'masked' } | { state: 'hidden' };

export interface Row {
	key: string;
	version: number | null;
	cells: Record<string, Cell>;
}

export type FilterOp = 'eq' | 'ne' | 'lt' | 'lte' | 'gt' | 'gte' | 'contains' | 'is_null' | 'not_null';

export interface Filter {
	column: string;
	op: FilterOp;
	value?: unknown;
}

/**
 * Query parameters. `after` is the previous page's opaque `next` (base64url
 * JSON `[sortValue, key]`), valid only with the same sort, q and filters.
 * `filters` is JSON-encoded `Filter[]`; `columns` is comma-separated.
 */
export interface BrowseQuery {
	after?: string;
	limit?: number;
	sort?: string;
	desc?: boolean;
	q?: string;
	filters?: string;
	columns?: string;
}

export interface BrowsePage {
	columns: string[];
	rows: Row[];
	next: string | null;
}

export interface HistoryEntry {
	version: number;
	at: string;
	actor: string;
	event: 'created' | 'updated' | 'deleted';
	event_seq: number | null;
	cells: Record<string, Cell>;
}

export interface RowHistory {
	items: HistoryEntry[];
}

export interface RevealRequest {
	table: string;
	key: string;
	column: string;
}

export interface RevealResponse {
	value: unknown;
}

export interface ExportRequest {
	table: string;
	columns?: string[];
	filters?: Filter[];
	q?: string;
}

export interface QueryRequest {
	sql: string;
}

export interface QueryResponse {
	columns: string[];
	rows: unknown[][];
	truncated: boolean;
	elapsed_ms: number;
	event_seq: number;
}

// ---- calls ----

export const catalogue = () => request<Catalogue>('GET', DAFTAR_PATHS.tables);

/** One page of rows; undefined query values are left out. */
export function browse(table: string, q: BrowseQuery = {}) {
	const qs = new URLSearchParams();
	for (const [k, v] of Object.entries(q)) if (v !== undefined && v !== '') qs.set(k, String(v));
	const s = qs.toString();
	return request<BrowsePage>('GET', s ? `${DAFTAR_PATHS.rows(table)}?${s}` : DAFTAR_PATHS.rows(table));
}

export const getRow = (table: string, key: string) => request<Row>('GET', DAFTAR_PATHS.row(table, key));
export const rowHistory = (table: string, key: string) =>
	request<RowHistory>('GET', DAFTAR_PATHS.history(table, key));
/** Writes a `data.revealed` event (table, key, column; never the value). */
export const reveal = (req: RevealRequest) => request<RevealResponse>('POST', DAFTAR_PATHS.reveal, req);
/** Records a `data.queried` event before running; owner only. */
export const runQuery = (sql: string) => request<QueryResponse>('POST', DAFTAR_PATHS.query, { sql } satisfies QueryRequest);

/**
 * CSV export (`data:export`, writes `data.exported`). The body is `text/csv`,
 * so this reads it as a blob instead of JSON; a refusal is still a `Problem`.
 */
export async function exportCsv(req: ExportRequest): Promise<Blob> {
	const res = await fetch(DAFTAR_PATHS.export, {
		method: 'POST',
		credentials: 'same-origin',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify(req)
	});
	if (res.ok) return res.blob();
	let p: Record<string, unknown> = {};
	try {
		const parsed: unknown = await res.json();
		if (parsed !== null && typeof parsed === 'object') p = parsed as Record<string, unknown>;
	} catch {
		// not JSON: the generic message below
	}
	const text = (v: unknown) => (typeof v === 'string' && v !== '' ? v : undefined);
	const generic = `خطای سرور (${res.status})`;
	throw new Problem({ status: res.status, title: text(p.title) ?? generic, detail: text(p.detail) ?? generic, code: text(p.code) });
}

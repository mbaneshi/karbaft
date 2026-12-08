/**
 * Daftar, the data dashboard: the API contract (types only, W0). Mirrors
 * `crates/server/src/api/daftar.rs`; lane D implements the routes, lane D2
 * adds the calls here. Signed-in, relative to the origin:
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
export type ColumnKind = 'text' | 'integer' | 'real' | 'boolean' | 'datetime' | 'json' | 'blob';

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

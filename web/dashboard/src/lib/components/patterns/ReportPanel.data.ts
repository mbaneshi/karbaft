/**
 * The report panel's data contract (FD-27 pattern; first consumer: Bazdid).
 * A panel is described by data, not by a choice of chart: the shape decides
 * the view, so an agent-built view only has to say what the data is.
 *
 * - `scalar` → StatCard (with the previous period when known)
 * - `series` → LineChart
 * - `ranking` → BarChart (or DonutChart for shares) over the first measure,
 *   plus a DataTable with every measure
 * - `table` → PlainTable: rows with an order of their own, all of them, no tools
 */
import type { Row } from '$lib/api/daftar';
import { formatValue, type ValueFormat } from '../data/format';
import type { Loader, TableColumn } from '../data/table';
import type { Rank, Series } from '../data/types';

/** One number column of a ranking. */
export interface Measure {
	key: string;
	label: string;
	format?: ValueFormat;
}

/** One text column of a ranking besides its key (e.g. a source's kind). */
export interface Dimension {
	key: string;
	label: string;
}

export interface RankingRow {
	key: string;
	/** Shown instead of the key. */
	label?: string;
	values: Record<string, number>;
	text?: Record<string, string>;
}

export interface ScalarData {
	shape: 'scalar';
	label: string;
	value: number;
	previous?: number | null;
	format?: ValueFormat;
	better?: 'up' | 'down';
	/** Daily values for a sparkline. */
	series?: number[];
}

export interface SeriesData {
	shape: 'series';
	/** Chart title; the panel title when absent. */
	label?: string;
	series: Series[];
	format?: ValueFormat;
}

export interface RankingData {
	shape: 'ranking';
	/** Heading of the key column. */
	keyLabel: string;
	measures: Measure[];
	dimensions?: Dimension[];
	rows: RankingRow[];
	/** `bar` (default) ranks, `donut` shows shares, `none` is the table only. */
	chart?: 'bar' | 'donut' | 'none';
	/** How many rows the chart shows (default 10); the table has them all. */
	top?: number;
	/** Rows the source left out (`Report.more`). */
	more?: number;
}

/**
 * A few rows with an order of their own (days, stages, steps), drawn as given.
 * A null is a number nobody could count. A longer list is a `ranking`.
 */
export interface TableData {
	shape: 'table';
	/** Heading of the first column. */
	keyLabel: string;
	measures: Measure[];
	dimensions?: Dimension[];
	rows: (Omit<RankingRow, 'values'> & { values: Record<string, number | null> })[];
}

/** More rows than this in a `table` is a mistake of whoever made the data. */
export const TABLE_ROWS = 50;

export type ReportData = ScalarData | SeriesData | RankingData | TableData;

export type ReportView = 'stat-card' | 'line-chart' | 'bar-chart' | 'donut-chart' | 'data-table' | 'plain-table';

/** The catalog entries a panel renders for its data, in order. */
export function viewsFor(data: ReportData): ReportView[] {
	switch (data.shape) {
		case 'scalar':
			return ['stat-card'];
		case 'series':
			return ['line-chart'];
		case 'ranking': {
			const chart = data.chart ?? 'bar';
			return chart === 'none' ? ['data-table'] : [chart === 'donut' ? 'donut-chart' : 'bar-chart', 'data-table'];
		}
		case 'table':
			// Said where it is built, never cut or hidden from the person who reads it.
			if (import.meta.env.DEV && data.rows.length > TABLE_ROWS) throw new Error(`a table of ${data.rows.length} rows: over ${TABLE_ROWS} is a ranking`);
			return ['plain-table'];
	}
}

/** Nothing to show: no rows, no points, or every value zero. */
export function isEmpty(data: ReportData): boolean {
	switch (data.shape) {
		case 'scalar':
			return false;
		case 'series':
			return data.series.every((s) => s.points.every((p) => !p.y));
		case 'ranking':
		case 'table':
			return data.rows.length === 0;
	}
}

/** Left-to-right isolation for paths and hosts inside Persian text. */
export const ltr = (s: string) => `⁦${s}⁩`;

const name = (r: RankingRow) => r.label ?? r.key;

/** The chart's ranking: the first measure, largest first, cut to `top`. */
export function chartRanks(data: RankingData): Rank[] {
	const m = data.measures[0]?.key;
	if (!m) return [];
	return [...data.rows]
		.sort((a, b) => (b.values[m] ?? 0) - (a.values[m] ?? 0))
		.slice(0, data.top ?? 10)
		.map((r) => ({ key: r.key, label: name(r), value: r.values[m] ?? 0 }));
}

/**
 * Table columns and an in-memory keyset loader for a ranking. Plain counts
 * are integer columns; durations and percentages are shown formatted but
 * sorted and filtered by their number. The cursor is the offset, opaque to
 * the table.
 */
export function rankingTable(data: RankingData): { columns: TableColumn[]; load: Loader } {
	const KEY = '__key';
	const dims = data.dimensions ?? [];
	const plain = (m: Measure) => (m.format ?? 'number') === 'number';
	const columns: TableColumn[] = [
		{ key: KEY, label: data.keyLabel, kind: 'text', sortable: true },
		...dims.map((d): TableColumn => ({ key: d.key, label: d.label, kind: 'text', sortable: true })),
		...data.measures.map((m): TableColumn => ({ key: m.key, label: m.label, kind: plain(m) ? 'integer' : 'text', sortable: true }))
	];
	const raw = (r: RankingRow, col: string): string | number =>
		col === KEY ? name(r) : col in (r.text ?? {}) ? r.text![col] : (r.values[col] ?? 0);

	const toRow = (r: RankingRow): Row => ({
		key: r.key,
		version: null,
		cells: Object.fromEntries([
			[KEY, { state: 'value', value: name(r) }],
			...dims.map((d) => [d.key, { state: 'value', value: r.text?.[d.key] ?? '' }]),
			...data.measures.map((m) => [
				m.key,
				{ state: 'value', value: plain(m) ? (r.values[m.key] ?? 0) : formatValue(r.values[m.key] ?? 0, m.format) }
			])
		])
	});

	const load: Loader = async (q) => {
		const first = data.measures[0]?.key;
		const sortKey = q.sort ?? first;
		const desc = q.sort ? !!q.desc : true;
		let list = data.rows.filter((r) =>
			q.filters.every((f) => {
				const v = raw(r, f.column);
				const want = f.value;
				switch (f.op) {
					case 'is_null':
						return v === '';
					case 'not_null':
						return v !== '';
					case 'contains':
						return String(v).includes(String(want ?? ''));
					case 'eq':
						return String(v) === String(want);
					case 'ne':
						return String(v) !== String(want);
					case 'lt':
						return Number(v) < Number(want);
					case 'lte':
						return Number(v) <= Number(want);
					case 'gt':
						return Number(v) > Number(want);
					case 'gte':
						return Number(v) >= Number(want);
				}
			})
		);
		if (sortKey) {
			list = [...list].sort((a, b) => {
				const va = raw(a, sortKey);
				const vb = raw(b, sortKey);
				const by = typeof va === 'number' && typeof vb === 'number' ? va - vb : String(va).localeCompare(String(vb), 'fa');
				return desc ? -by : by;
			});
		}
		const start = q.after ? Number(q.after) : 0;
		const page = list.slice(start, start + q.limit).map(toRow);
		const end = start + page.length;
		return {
			rows: page.map((r) => ({ ...r, cells: Object.fromEntries(Object.entries(r.cells).filter(([k]) => q.columns.includes(k))) })),
			next: end < list.length ? String(end) : null
		};
	};
	return { columns, load };
}

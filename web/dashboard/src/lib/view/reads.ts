/**
 * Where a view's facts come from (UI primitives stage 6b-1): a read
 * provider answers a node's `bind` at render time, as the signed-in person,
 * through the routes that already serve those screens. `apiReads` calls the
 * API; `galleryReads` answers the gallery's fixtures from memory; `givenReads`
 * answers from what a screen's route already loaded.
 */
import type { Snippet } from 'svelte';
import type { Filter, Row } from '$lib/api/daftar';
import type { Overview } from '$lib/api/bazdid';
import type { ViewBind } from '$lib/api/views';
import type {
	CommandRunner,
	EntityDescription,
	HistoryLoader,
	Linker,
	ListLoader,
	ListState,
	Revealer,
	RowLoader,
	ValueLoader
} from '$lib/components/patterns';
import type { TableColumn } from '$lib/components/data';
import { axisLabel } from '$lib/components/data/format';
import type { ReportData } from '$lib/components/patterns/ReportPanel.data';
import { BAZDID } from '$lib/messages/bazdid';

export type Item = Record<string, unknown>;

/** Where a given item keeps its read's state, under a key no read's field can have. */
export const READ = '$read';

export interface ReadState {
	status: 'loading' | 'ready' | 'error';
	error?: string;
	retry?: () => unknown;
}

export interface Narrowing {
	field: string;
	label: string;
	/** The field's own choices, in its own words. */
	options: { value: string; label: string }[];
	/** The list's load for one choice. */
	load: (value: string) => ListLoader;
}

/** What list-detail, data-table and entity-form take from a records read. */
export interface RecordsSource {
	/** Its load takes what a person types: in the titles only, or in all text. */
	searches?: 'names' | 'all';
	/** The list narrowed by one closed field; `undefined` for a field that is not closed. */
	narrow?: (field: string) => Narrowing | undefined;
	/** The gallery's sample records: nothing they do reaches a server. */
	sample?: boolean;
	entity: EntityDescription;
	/** The column a row is called by where the first one does not name it. */
	named?: string;
	load: ListLoader;
	pageSize?: number;
	loadRow?: RowLoader;
	loadHistory?: HistoryLoader;
	reveal?: Revealer;
	loadValue?: ValueLoader;
	run?: CommandRunner;
	link?: Linker;
	revealSlot?: Snippet<[{ row: Row; column: TableColumn }]>;
	/** The filters the list starts with (a link from another table). */
	filters?: Filter[];
	/** Extra toolbar buttons (export); receives what the list shows. */
	actions?: Snippet<[ListState]>;
	/** The row an entity form edits; absent: the form creates. */
	row?: { id: string; version: number; value: Record<string, unknown>; title?: string };
	/** The records' own module may only be read. */
	locked?: boolean;
	/** The list's table breaks its text onto lines, where today's page for it does. */
	wraps?: boolean;
}

export interface ReadProvider {
	/** One item for a scalar read; undefined while loading. */
	item(bind: ViewBind): Item | undefined | Promise<Item>;
	/** The loaders of a records read; synchronous where nothing must be fetched first. */
	records(bind: ViewBind): RecordsSource | Promise<RecordsSource>;
	/** The items of a public source, for a repeat. */
	items(bind: ViewBind): Item[] | Promise<Item[]>;
}

/**
 * A read provider made of what a screen already loaded (UI primitives stage
 * 6b-2): nothing is fetched, so the tree draws in the same frame as the
 * route's own markup would. The route keeps its read, its permissions and
 * its waiting, failed and empty states; the node's `bind` still says what
 * is read.
 */
export function givenReads(given: { item?: Item; records?: RecordsSource }): ReadProvider {
	return {
		item: () => given.item,
		records: () => {
			if (!given.records) throw new Error('screen: no records given');
			return given.records;
		},
		items: () => []
	};
}

/**
 * `bazdid.overview` as one item with its declared fields. `ends` is the
 * trend's first and last day as axis labels (undefined when the trend has
 * one day or none) and `trend` is both daily series as a report panel's
 * data: the Bazdid route's own expressions, so both drawings show the same.
 */
export function bazdidItem(o: Overview): Item {
	const p = o.previous;
	const ends: [string, string] | undefined =
		o.trend.length > 1 ? [axisLabel(o.trend[0].day), axisLabel(o.trend[o.trend.length - 1].day)] : undefined;
	const trend: ReportData = {
		shape: 'series',
		label: BAZDID.trendDesc,
		series: [
			{ id: 'visitors', label: BAZDID.visitors, points: o.trend.map((d) => ({ x: d.day, y: d.visitors })) },
			{ id: 'views', label: BAZDID.views, points: o.trend.map((d) => ({ x: d.day, y: d.views })) }
		]
	};
	return {
		visitors: o.totals.visitors,
		views: o.totals.views,
		avg_seconds: o.totals.avg_seconds,
		bounce_rate: o.totals.bounce_rate,
		previous_visitors: p?.visitors ?? null,
		previous_views: p?.views ?? null,
		previous_avg_seconds: p?.avg_seconds ?? null,
		previous_bounce_rate: p?.bounce_rate ?? null,
		visitors_by_day: o.trend.map((d) => d.visitors),
		views_by_day: o.trend.map((d) => d.views),
		days: o.trend.map((d) => d.day),
		ends,
		trend
	};
}

/**
 * A record page's head and its form name one `entities.row`: it is read once.
 * An answer that has come is forgotten, so the next asking reads again.
 */
export function onceRows(reads: ReadProvider): ReadProvider {
	const asked = new Map<string, ReturnType<ReadProvider['records']>>();
	return {
		...reads,
		records: (bind) => {
			if (bind.from !== 'entities.row') return reads.records(bind);
			const key = JSON.stringify(bind);
			const waiting = asked.get(key);
			if (waiting) return waiting;
			const answer = reads.records(bind);
			if (answer instanceof Promise) {
				const forget = () => void asked.delete(key);
				asked.set(key, answer);
				answer.then(forget, forget);
			}
			return answer;
		}
	};
}

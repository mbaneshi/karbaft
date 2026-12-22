import { Problem } from '$lib/api';
import type { Row } from '$lib/api/daftar';
import type { ViewNode } from '$lib/api/views';
import type { CatalogEntry } from '$lib/components/catalog';
import type { TableColumn } from '$lib/components/data';
import { DAYS, memoryLoader } from '$lib/components/data/fixtures';
import { problemMessage } from '$lib/messages';
import { AGENT } from '$lib/messages/agent';
import AnswerView from './AnswerView.svelte';
import { galleryReads, OVERVIEW } from './galleryReads';
import { bazdidItem, type ReadProvider, type RecordsSource } from './reads';

/** Every code a read's route can refuse with, and the one sentence for anything else; what the person reads. */
const CODES = ['auth.forbidden', 'auth.unauthenticated', 'internal'];
const errors = [
	...CODES.map((code) => ({ code, message: problemMessage(new Problem({ status: 400, title: '', detail: '', code })) })),
	{ code: 'any other failure of a read or of the drawing', message: AGENT.viewFailed }
];

const OVERVIEW_BIND = { from: 'bazdid.overview', where: { days: 30, compare: true } };

const card = (id: string, label: string, field: string, extra: Record<string, unknown> = {}): ViewNode => ({
	id,
	type: 'stat-card',
	props: { label, value: `{{item.${field}}}`, previous: `{{item.previous_${field}}}`, ...extra },
	bind: OVERVIEW_BIND
});

const days = { series: '{{item.visitors_by_day}}', ends: '{{item.ends}}' };

const TOTALS: ViewNode = {
	id: 'totals',
	type: 'view-grid',
	props: { gap: 'm', min: 'card', label: 'خلاصهٔ بازدید' },
	children: [
		card('visitors', 'بازدیدکنندگان', 'visitors', days),
		card('views', 'بازدید', 'views', { series: '{{item.views_by_day}}', ends: '{{item.ends}}' }),
		card('bounce', 'نرخ پرش', 'bounce_rate', { format: 'percent', better: 'down' })
	]
};
const TREND: ViewNode = { id: 'trend', type: 'report-panel', props: { title: 'روند روزانه', data: '{{item.trend}}' }, bind: OVERVIEW_BIND };
const POSTS: ViewNode = {
	id: 'posts',
	type: 'data-table',
	props: { label: 'نوشته‌ها', pageSize: 5, tools: false },
	bind: { from: 'daftar.browse', where: { table: 'site_post' } }
};

/** An answer with stat cards, a chart in a panel and a table: the tree the browser test draws in the conversation. */
export const ANSWER: ViewNode = { id: '', type: 'view', props: {}, children: [TOTALS, TREND, POSTS] };
const NO_TABLE: ViewNode = { id: '', type: 'view', props: {}, children: [TOTALS, TREND] };

const POST_COLUMNS: TableColumn[] = [
	{ key: 'title', label: 'عنوان', kind: 'text', sortable: true, mask: 'visible' },
	{ key: 'published_at', label: 'زمان انتشار', kind: 'datetime', sortable: true, mask: 'visible' },
	{ key: 'published', label: 'منتشر شده', kind: 'boolean', sortable: true, mask: 'visible' }
];
const TITLES = ['چرا سایت برای کسب‌وکار کوچک مهم است', 'راهنمای نوشتن معرفی کوتاه', 'ساعت کاری تازه', 'پرسش‌های پرتکرار مشتریان', 'از سفارش تا تحویل'];
const POST_ROWS: Row[] = TITLES.map((title, i) => ({
	key: String(i + 1),
	version: 1,
	cells: { title: { state: 'value', value: title }, published_at: { state: 'value', value: DAYS[DAYS.length - 1 - i] }, published: { state: 'value', value: true } }
}));
const TABLE: RecordsSource = {
	entity: { label: 'نوشته', labelPlural: 'نوشته‌ها', columns: POST_COLUMNS, schema: { type: 'object', properties: {} }, commands: {} },
	load: memoryLoader(POST_ROWS)
};

/** The gallery's reads, answered from memory: the overview of the gallery's visits and a table of posts. */
const loaded: ReadProvider = { ...galleryReads, records: () => TABLE };
const waiting: ReadProvider = { ...loaded, item: () => new Promise(() => {}) };
const failing: ReadProvider = { ...loaded, item: () => Promise.reject(new Error('gallery: the read fails')) };
const quiet: ReadProvider = {
	...loaded,
	item: () => bazdidItem({ ...OVERVIEW, totals: { visitors: 0, views: 0, avg_seconds: 0, bounce_rate: 0 }, trend: [], previous: null })
};

export const entry: CatalogEntry = {
	id: 'answer-view',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نمای پاسخ دستیار',
	summary:
		"The frame of the view a reply of the assistant carries, drawn under the reply. The view is a tree of catalog entries the assistant is offered (stat cards, a report panel, a data table, in a stack or a grid), checked by the server; it holds types, words, binds and paths, never a figure. The frame reads each distinct read of the tree once, as the signed-in person, when the view is drawn, and shows one waiting state, one failed state with a retry and one empty state for the whole view. What it hands the tree is read only: nothing in an answer runs a command, opens a record for editing or reveals a masked cell. A view that is not open (an older answer) shows a button and reads when it is pressed, so an old answer shows today's data and says so.",
	component: AnswerView,
	props: [
		{ name: 'root', type: 'ViewNode', required: true, doc: 'The view tree: a root of type `view`, as `ChatReply.view` and a stored message carry it.' },
		{ name: 'reads', type: 'ReadProvider', doc: 'Where the facts come from. Default `apiReads()`: the routes of the API, as the signed-in person.' },
		{ name: 'open', type: 'boolean', doc: 'Default true. False: a button «نمایش نما»; the view reads when it is pressed and then stays drawn.' },
		{ name: 'label', type: 'string', doc: 'Accessible name of the region. Default «نمای پاسخ»; unique when a screen shows several.' }
	],
	variants: [],
	slots: [],
	reads: ['--space-gap-inline', '--space-gap-stack', '--color-text-muted', '--font-size-sm'],
	data: {
		shape: 'records',
		fields: 'what the tree binds, each distinct read once: one item of `bazdid.overview` (the declared fields), the rows of a Daftar table through `daftar.browse` (description and list only), the items of a public source for a repeat',
		source: 'views.ViewNode; GET /v1/views names the reads'
	},
	operations: {
		commands: [
			{ name: 'GET /v1/bazdid/overview', input: '{ from, to, compare }', output: 'bazdid.Overview' },
			{ name: 'GET /v1/daftar/tables', input: '-', output: 'daftar.Catalogue' },
			{ name: 'GET /v1/daftar/tables/{table}/rows', input: 'daftar.BrowseQuery', output: 'daftar.BrowsePage' },
			{ name: 'GET /v1/modules', input: '-', output: 'the record descriptions' },
			{ name: 'GET /v1/sources/{name}', input: '{ where?, limit? }', output: '{ items }' }
		],
		errors
	},
	phone: 'One column as wide as the conversation; a grid of cards folds to one or two columns and the table becomes cards, as each entry does by itself.',
	motion: { none: 'Static; the skeleton does not move.', full: 'Only the skeleton shimmer while the view is read.' },
	permissions: [
		'signed in (bazdid.overview, a public source)',
		'<type>:read on an entity table (daftar.browse); without it the route answers 403 and the frame shows its failed state'
	],
	keyboard: 'Closed: Tab reaches the button «نمایش نما»; Enter or Space opens the view. Failed: Tab reaches «تلاش دوباره». Drawn: the keys of the entries inside (the table is one tab stop with arrow keys).',
	fixtures: [
		{ id: 'loaded', label: 'پاسخ با کارت، نمودار و جدول', props: { root: ANSWER, reads: loaded, label: 'نمای پاسخ: آماده' } },
		{ id: 'waiting', label: 'در حال خواندن', props: { root: ANSWER, reads: waiting, label: 'نمای پاسخ: در حال خواندن' } },
		{ id: 'failed', label: 'خواندن ناموفق، با تلاش دوباره', props: { root: ANSWER, reads: failing, label: 'نمای پاسخ: ناموفق' } },
		{ id: 'empty', label: 'هنوز داده‌ای نیست', props: { root: NO_TABLE, reads: quiet, label: 'نمای پاسخ: بدون داده' } },
		{ id: 'older', label: 'نمای یک پاسخ قدیمی‌تر', props: { root: ANSWER, reads: loaded, open: false, label: 'نمای پاسخ: قدیمی‌تر' } }
	]
};

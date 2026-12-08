import type { CatalogEntry } from '../catalog';
import ReportPanel from './ReportPanel.svelte';
import { EMPTY, RANKING, SCALAR, SERIES, SHARES } from './ReportPanel.fixtures';

export const entry: CatalogEntry = {
	id: 'report-panel',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پنل گزارش',
	summary:
		'Title + range caption + the view the data shape calls for: scalar → StatCard, series → LineChart, ranking → BarChart (or DonutChart for shares) over the first measure plus a DataTable of every measure. Loading, error and empty (with the reason) are part of the pattern. Data-driven: the caller (a screen or an agent-built view) only describes the data.',
	component: ReportPanel,
	props: [
		{ name: 'title', type: 'string', required: true, doc: 'Panel heading; also the table name.' },
		{ name: 'caption', type: 'string', doc: 'The range in words.' },
		{ name: 'data', type: 'ReportData | null', required: true, doc: "{ shape: 'scalar' | 'series' | 'ranking', … } (ReportPanel.data.ts)." },
		{ name: 'status', type: "'loading' | 'ready' | 'error'", doc: 'Default ready.' },
		{ name: 'error', type: 'string', doc: 'Shown in the error panel.' },
		{ name: 'onretry', type: '() => void', doc: 'Retry button in the error panel.' },
		{ name: 'emptyTitle', type: 'string', doc: 'Empty-state title.' },
		{ name: 'emptyText', type: 'string', doc: 'Why the report may be empty.' },
		{ name: 'note', type: 'string', doc: 'One line under the view (e.g. rows left out).' },
		{ name: 'level', type: '2 | 3', doc: 'Heading level (default 2).' }
	],
	variants: ['scalar', 'series', "ranking: chart 'bar' | 'donut' | 'none'"],
	slots: [],
	reads: ['--space-gap-stack', '--kit-font-size-lg', '--kit-font-size-sm', '--kit-color-text-muted', 'and what StatCard, LineChart, BarChart, DonutChart, DataTable read'],
	data: {
		shape: 'ranking',
		fields:
			"scalar { label, value, previous?, format?, better?, series? } | series { label?, series: Series[], format? } | ranking { keyLabel, measures: { key, label, format? }[], dimensions?, rows: { key, label?, values, text? }[], chart?, top?, more? }",
		source: 'bazdid.Overview / Report<T> / Devices / Paths'
	},
	phone: 'Stacks: heading and caption wrap; the chart fills the width; the table turns its rows into cards (DataTable container query).',
	motion: { none: 'Static.', full: 'Static (the skeleton shimmers while loading, as Skeleton does).' },
	permissions: [],
	keyboard: 'Nothing of its own: the chart is one tab stop with arrow exploration; the table is a grid with one tab stop.',
	fixtures: [
		{ id: 'scalar', label: 'عدد با دورهٔ قبل', props: { title: 'بازدیدکنندگان', caption: 'از ۴ آذر تا ۱۷ آذر', data: SCALAR } },
		{ id: 'series', label: 'سری روزانه', props: { title: 'روند روزانه', caption: 'از ۴ آذر تا ۱۷ آذر', data: SERIES } },
		{ id: 'ranking', label: 'رتبه‌بندی با جدول', props: { title: 'صفحه‌ها', caption: 'از ۴ آذر تا ۱۷ آذر', data: RANKING } },
		{ id: 'shares', label: 'سهم‌ها (دونات)', props: { title: 'نوع دستگاه', data: SHARES } },
		{ id: 'empty', label: 'خالی با دلیل', props: { title: 'صفحه‌ها (خالی)', data: EMPTY, emptyText: 'آمار از روز راه‌اندازی جمع می‌شود.' } },
		{ id: 'error', label: 'خطا', props: { title: 'صفحه‌ها (خطا)', data: null, status: 'error', error: 'ارتباط با سرور برقرار نشد.' } }
	]
};

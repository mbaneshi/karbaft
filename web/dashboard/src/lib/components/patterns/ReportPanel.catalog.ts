import type { CatalogEntry } from '../catalog';
import ReportPanel from './ReportPanel.svelte';
import { DAYS, EMPTY, RANKING, SCALAR, SERIES, SHARES } from './ReportPanel.fixtures';

export const entry: CatalogEntry = {
	id: 'report-panel',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پنل گزارش',
	summary:
		'Title + range caption + the view the data shape calls for: scalar → StatCard, series → LineChart, ranking → BarChart (or DonutChart for shares) over the first measure plus a DataTable of every measure, table → PlainTable for rows with an order of their own. Loading, error and empty (with the reason) are part of the pattern. Data-driven: the caller (a screen or an agent-built view) only describes the data.',
	component: ReportPanel,
	definition: 'report-panel',
	variants: ['scalar', 'series', "ranking: chart 'bar' | 'donut' | 'none'", 'table'],
	slots: [],
	reads: ['--space-gap-stack', '--font-size-lg', '--font-size-sm', '--color-text-muted', 'and what StatCard, LineChart, BarChart, DonutChart, DataTable read'],
	data: {
		shape: 'ranking',
		fields:
			"scalar { label, value, previous?, format?, better?, series? } | series { label?, series: Series[], format? } | ranking { keyLabel, measures: { key, label, format? }[], dimensions?, rows: { key, label?, values, text? }[], chart?, top?, more? } | table { keyLabel, measures, dimensions?, rows: values may be null }[]",
		source: 'bazdid.Overview / Report<T> / Devices / Paths'
	},
	phone: "Stacks: heading and caption wrap; the chart fills the width; a ranking's table turns its rows into cards (DataTable container query), a plain table stays a table.",
	motion: { none: 'Static.', full: 'Static (the skeleton shimmers while loading, as Skeleton does).' },
	permissions: [],
	keyboard: 'Nothing of its own: the chart is one tab stop with arrow exploration; the table is a grid with one tab stop.',
	fixtures: [
		{ id: 'scalar', label: 'عدد با دورهٔ قبل', props: { title: 'بازدیدکنندگان', caption: 'از ۴ آذر تا ۱۷ آذر', data: SCALAR } },
		{ id: 'series', label: 'سری روزانه', props: { title: 'روند روزانه', caption: 'از ۴ آذر تا ۱۷ آذر', data: SERIES } },
		{ id: 'ranking', label: 'رتبه‌بندی با جدول', props: { title: 'صفحه‌ها', caption: 'از ۴ آذر تا ۱۷ آذر', data: RANKING } },
		{ id: 'shares', label: 'سهم‌ها (دونات)', props: { title: 'نوع دستگاه', data: SHARES } },
		{ id: 'table', label: 'جدول با ترتیب خودش', props: { title: 'روزها', data: DAYS } },
		{ id: 'empty', label: 'خالی با دلیل', props: { title: 'صفحه‌ها (خالی)', data: EMPTY, emptyText: 'آمار از روز راه‌اندازی جمع می‌شود.' } },
		{ id: 'error', label: 'خطا', props: { title: 'صفحه‌ها (خطا)', data: null, status: 'error', error: 'ارتباط با سرور برقرار نشد.' } }
	]
};

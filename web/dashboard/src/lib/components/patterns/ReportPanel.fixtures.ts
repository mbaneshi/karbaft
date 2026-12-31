/** Sample report data for the report panel's catalog fixtures and tests (Bazdid-shaped, deterministic). */
import { PAGES, VISITS } from '../data/fixtures';
import type { RankingData, ScalarData, SeriesData, TableData } from './ReportPanel.data';

export const SCALAR: ScalarData = {
	shape: 'scalar',
	label: 'بازدیدکنندگان',
	value: 2086,
	previous: 1740,
	series: VISITS[0].points.map((p) => p.y)
};

export const SERIES: SeriesData = { shape: 'series', label: 'بازدید روزانه', series: VISITS };

export const RANKING: RankingData = {
	shape: 'ranking',
	keyLabel: 'صفحه',
	measures: [
		{ key: 'views', label: 'بازدید' },
		{ key: 'visitors', label: 'بازدیدکننده' },
		{ key: 'avg', label: 'میانگین زمان', format: 'duration' }
	],
	rows: PAGES.map((p, i) => ({
		key: p.key,
		label: p.label,
		values: { views: p.value, visitors: Math.round(p.value * 0.45), avg: 40 + i * 17 }
	})),
	top: 5
};

export const SHARES: RankingData = {
	shape: 'ranking',
	keyLabel: 'دستگاه',
	chart: 'donut',
	measures: [{ key: 'views', label: 'بازدید' }],
	rows: [
		{ key: 'phone', label: 'گوشی', values: { views: 3120 } },
		{ key: 'desktop', label: 'رایانه', values: { views: 1290 } },
		{ key: 'tablet', label: 'تبلت', values: { views: 240 } }
	]
};

export const EMPTY: RankingData = { ...RANKING, rows: [] };

/** Days, newest first: an order of their own, a zero and an unknown. */
export const DAYS: TableData = {
	"shape": "table",
	"keyLabel": "روز",
	"measures": [
		{
			"key": "calls",
			"label": "تماس"
		},
		{
			"key": "messages",
			"label": "پیام"
		}
	],
	"rows": [
		{
			"key": "2026-12-08",
			"label": "۱۷ آذر",
			"values": {
				"calls": 0,
				"messages": 2
			}
		},
		{
			"key": "2026-12-07",
			"label": "۱۶ آذر",
			"values": {
				"calls": 3,
				"messages": null
			}
		},
		{
			"key": "2026-12-06",
			"label": "۱۵ آذر",
			"values": {
				"calls": 1,
				"messages": 0
			}
		}
	]
};

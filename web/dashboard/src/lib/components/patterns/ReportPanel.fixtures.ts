/** Sample report data for the report panel's catalog fixtures and tests (Bazdid-shaped, deterministic). */
import { PAGES, VISITS } from '../data/fixtures';
import type { RankingData, ScalarData, SeriesData } from './ReportPanel.data';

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

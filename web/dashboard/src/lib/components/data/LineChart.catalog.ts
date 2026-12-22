import type { CatalogEntry } from '../catalog';
import LineChart from './LineChart.svelte';
import { VISITORS_ONLY, VISITS } from './fixtures';

export const entry: CatalogEntry = {
	id: 'line-chart',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نمودار خطی',
	summary: 'Values over days for up to six series; Jalali day labels, Persian digits, crosshair tooltip, data-table fallback.',
	component: LineChart,
	definition: 'line-chart',
	variants: ['line', 'area (single series)'],
	slots: [],
	reads: ['--color-text-default', '--color-surface-raised', '--color-surface-inverse', '--color-focus-ring', '--color-data-series-1…6', '--color-data-grid', '--color-text-muted'],
	data: { shape: 'series', fields: 'Series { id, label, points: { x: day, y: number }[] }', source: 'bazdid.Overview.trend' },
	phone: 'Fills its container; x labels thin out to fit; the legend wraps above the plot.',
	motion: { none: 'Static; the tooltip appears without transition.', full: 'Same as none: charts do not animate (no draw-in), so nothing changes with the motion level.' },
	permissions: [],
	keyboard: 'The plot is one tab stop; arrows walk the days in reading order and announce every series value; Home/End; Escape clears.',
	fixtures: [
		{ id: 'two-series', label: 'دو سری', props: { title: 'بازدید روزانه', description: '۱۴ روز گذشته', series: VISITS } },
		{ id: 'area', label: 'یک سری با سطح', props: { title: 'بازدیدکنندگان', series: VISITORS_ONLY, area: true, height: 180 } }
	]
};

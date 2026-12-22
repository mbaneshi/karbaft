import type { CatalogEntry } from '../catalog';
import BarChart from './BarChart.svelte';
import { PAGES, VISITORS_ONLY } from './fixtures';

export const entry: CatalogEntry = {
	id: 'bar-chart',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نمودار میله‌ای',
	summary: 'One measure per category: a horizontal ranking with labels and values, or vertical bars over ordered categories.',
	component: BarChart,
	definition: 'bar-chart',
	variants: ['horizontal (ranking)', 'vertical'],
	slots: [],
	reads: ['--color-text-default', '--color-surface-raised', '--color-surface-inverse', '--color-focus-ring', '--color-data-series-1…6', '--color-data-grid', '--color-text-muted'],
	data: { shape: 'ranking', fields: 'Rank { key, label?, value }', source: 'bazdid.Report<PageRow> (views by path)' },
	phone: 'Horizontal: the label column takes a third of the width. Vertical: labels thin out.',
	motion: { none: 'Static; the tooltip appears without transition.', full: 'Same as none: charts do not animate (no draw-in), so nothing changes with the motion level.' },
	permissions: [],
	keyboard: 'One tab stop; arrows walk the bars and announce label and value.',
	fixtures: [
		{ id: 'ranking', label: 'رتبه‌بندی صفحه‌ها', props: { title: 'پربازدیدترین صفحه‌ها', data: PAGES } },
		{
			id: 'vertical',
			label: 'ستونی روزانه',
			props: { title: 'بازدیدکنندگان روزانه', orientation: 'vertical', data: VISITORS_ONLY[0].points.map((p) => ({ key: p.x, value: p.y })) }
		}
	]
};

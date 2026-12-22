import type { CatalogEntry } from '../catalog';
import DonutChart from './DonutChart.svelte';
import { BROWSERS, DEVICES } from './fixtures';

export const entry: CatalogEntry = {
	id: 'donut-chart',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نمودار حلقه‌ای',
	summary: 'Shares of a whole; past five parts the rest folds into «سایر». Total in the hole, shares in the legend.',
	component: DonutChart,
	definition: 'donut-chart',
	variants: ['donut'],
	slots: [],
	reads: ['--color-text-default', '--color-surface-raised', '--color-surface-inverse', '--color-focus-ring', '--color-data-series-1…6', '--color-data-grid', '--color-text-muted', '--color-data-other'],
	data: { shape: 'ranking', fields: 'Rank { key, label?, value }', source: 'bazdid.Devices.classes / browsers' },
	phone: 'The legend wraps under the donut.',
	motion: { none: 'Static; the tooltip appears without transition.', full: 'Same as none: charts do not animate (no draw-in), so nothing changes with the motion level.' },
	permissions: [],
	keyboard: 'One tab stop; arrows walk the slices and announce value and share.',
	fixtures: [
		{ id: 'devices', label: 'سه بخش', props: { title: 'دستگاه‌ها', data: DEVICES } },
		{ id: 'folded', label: 'بیش از شش بخش', props: { title: 'مرورگرها', data: BROWSERS } }
	]
};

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
	props: [
		{ name: 'title', type: 'string', required: true, doc: 'Chart title.' },
		{ name: 'description', type: 'string', doc: 'One line under the title.' },
		{ name: 'data', type: 'Rank[]', required: true, doc: 'Parts; zero values are dropped.' },
		{ name: 'format', type: 'ValueFormat', doc: 'How values print.' },
		{ name: 'size', type: 'number', doc: 'Diameter in px (default 180).' }
	],
	variants: ['donut'],
	slots: [],
	reads: ['--color-text-default', '--color-surface-raised', '--color-surface-inverse', '--color-focus-ring', '--kit-data-series-1…6 (stand-in, data.css)', '--kit-data-grid', '--kit-color-text-muted', '--kit-data-other'],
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

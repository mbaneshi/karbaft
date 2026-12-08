import type { CatalogEntry } from '../catalog';
import StackedBarChart from './StackedBarChart.svelte';
import { DEVICE_DAYS } from './fixtures';

export const entry: CatalogEntry = {
	id: 'stacked-bar-chart',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نمودار میله‌ای انباشته',
	summary: 'Parts of a whole per category, up to six series, 2 px surface gaps between segments, totals in the tooltip and table.',
	component: StackedBarChart,
	props: [
		{ name: 'title', type: 'string', required: true, doc: 'Chart title.' },
		{ name: 'description', type: 'string', doc: 'One line under the title.' },
		{ name: 'categories', type: 'string[]', required: true, doc: 'Category keys (days shown in Jalali).' },
		{ name: 'series', type: 'StackSeries[]', required: true, doc: '{ id, label, values[] } aligned with categories.' },
		{ name: 'format', type: 'ValueFormat', doc: 'How values print.' },
		{ name: 'height', type: 'number', doc: 'Plot height (default 240).' }
	],
	variants: ['vertical'],
	slots: [],
	reads: ['--color-text-default', '--color-surface-raised', '--color-surface-inverse', '--color-focus-ring', '--kit-data-series-1…6 (stand-in, data.css)', '--kit-data-grid', '--kit-color-text-muted'],
	data: { shape: 'series', fields: 'categories: string[]; StackSeries { id, label, values: number[] }', source: 'bazdid.Devices per day' },
	phone: 'Bars narrow with the container; labels thin out; legend wraps.',
	motion: { none: 'Static; the tooltip appears without transition.', full: 'Same as none: charts do not animate (no draw-in), so nothing changes with the motion level.' },
	permissions: [],
	keyboard: 'One tab stop; arrows walk the categories and announce every part and the total.',
	fixtures: [{ id: 'devices', label: 'دستگاه‌ها در هفته', props: { title: 'بازدید بر پایهٔ دستگاه', description: '۷ روز گذشته', ...DEVICE_DAYS } }]
};

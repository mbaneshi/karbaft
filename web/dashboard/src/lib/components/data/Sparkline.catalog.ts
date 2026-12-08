import type { CatalogEntry } from '../catalog';
import Sparkline from './Sparkline.svelte';
import { VISITS } from './fixtures';

export const entry: CatalogEntry = {
	id: 'sparkline',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'خط روند کوچک',
	summary: 'A word-sized trend line without axes; its accessible name states the first and last value.',
	component: Sparkline,
	props: [
		{ name: 'values', type: 'number[]', required: true, doc: 'In time order; the first is at the inline start.' },
		{ name: 'label', type: 'string', required: true, doc: 'What it measures; part of the accessible name.' },
		{ name: 'format', type: 'ValueFormat', doc: 'How the named values print.' },
		{ name: 'width / height', type: 'number', doc: 'Default 96 × 28.' },
		{ name: 'series', type: 'number', doc: 'Categorical slot (0-based).' }
	],
	variants: ['line'],
	slots: [],
	reads: ['--kit-data-series-1…6 (stand-in, data.css)'],
	data: { shape: 'series', fields: 'number[]', source: 'bazdid.Overview.trend[].visitors' },
	phone: 'Fixed size; sits inline.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'visitors', label: 'بازدیدکننده', props: { label: 'بازدیدکننده', values: VISITS[0].points.map((p) => p.y) } },
		{ id: 'wide', label: 'پهن، سری دوم', props: { label: 'بازدید', values: VISITS[1].points.map((p) => p.y), width: 200, height: 40, series: 1 } }
	]
};

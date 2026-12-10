import type { CatalogEntry } from '../catalog';
import Sparkline from './Sparkline.svelte';
import { VISITS } from './fixtures';

export const entry: CatalogEntry = {
	id: 'sparkline',
	kind: 'component',
	surface: 'dashboard',
	version: '2.0.0',
	title: 'خط روند کوچک',
	summary: 'A small trend line; time runs left to right even in RTL, the last value dotted; optional baseline and soft fill; its accessible name states the first and last value.',
	component: Sparkline,
	props: [
		{ name: 'values', type: 'number[]', required: true, doc: 'In time order; the first is on the left, even in RTL.' },
		{ name: 'label', type: 'string', required: true, doc: 'What it measures; part of the accessible name.' },
		{ name: 'format', type: 'ValueFormat', doc: 'How the named values print.' },
		{ name: 'width / height', type: 'number', doc: 'Default 96 × 28.' },
		{ name: 'series', type: 'number', doc: 'Categorical slot (0-based).' },
		{ name: 'axis', type: 'boolean', doc: 'A light baseline at zero and a soft fill (stands on its own).' }
	],
	variants: ['line', 'with baseline'],
	slots: [],
	reads: ['--color-data-series-1…6'],
	data: { shape: 'series', fields: 'number[]', source: 'bazdid.Overview.trend[].visitors' },
	phone: 'Fixed size; sits inline.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'visitors', label: 'بازدیدکننده', props: { label: 'بازدیدکننده', values: VISITS[0].points.map((p) => p.y) } },
		{ id: 'wide', label: 'پهن، سری دوم', props: { label: 'بازدید', values: VISITS[1].points.map((p) => p.y), width: 200, height: 40, series: 1 } },
		{ id: 'axis', label: 'با خط پایه', props: { label: 'بازدید', values: VISITS[1].points.map((p) => p.y), width: 240, height: 36, axis: true } }
	]
};

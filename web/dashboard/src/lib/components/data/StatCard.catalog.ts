import type { CatalogEntry } from '../catalog';
import StatCard from './StatCard.svelte';
import { VISITS } from './fixtures';
import { axisLabel } from './format';

export const entry: CatalogEntry = {
	id: 'stat-card',
	kind: 'component',
	surface: 'dashboard',
	version: '2.0.0',
	title: 'کارت آمار',
	summary: 'One headline number with its change against the previous period, in words and an arrow; optional trend strip (full-width sparkline under the number, oldest day left, newest right with its value).',
	component: StatCard,
	props: [
		{ name: 'label', type: 'string', required: true, doc: 'What the number is.' },
		{ name: 'value', type: 'number', required: true, doc: 'This period.' },
		{ name: 'previous', type: 'number | null', doc: 'The previous period (Bazdid compare); null hides the change.' },
		{ name: 'format', type: 'ValueFormat', doc: 'number | percent | duration | rial | compact.' },
		{ name: 'better', type: "'up' | 'down'", doc: 'Which direction is good; colours the change.' },
		{ name: 'series', type: 'number[]', doc: 'Daily values, oldest first: a trend strip under the number.' },
		{ name: 'ends', type: '[string, string]', doc: 'Labels for the first and last point (Jalali days); the last also shows its value.' },
		{ name: 'hint', type: 'string', doc: 'A short note under the change.' },
		{ name: 'compare', type: 'boolean', doc: 'Show the change against the previous period (default on); off for a balance.' }
	],
	variants: ['plain', 'with trend strip'],
	slots: [],
	reads: ['--color-surface-raised', '--color-border-default', '--color-state-success', '--color-state-danger', '--color-text-muted', '--radius-card'],
	data: { shape: 'scalar', fields: 'value: number; previous: number | null', source: 'bazdid.Overview.totals / previous' },
	phone: 'The trend strip fills the card width at every size; two cards per row on a phone.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'up', label: 'افزایش با خط روند', props: { label: 'بازدیدکنندگان', value: 2086, previous: 1740, series: VISITS[0].points.map((p) => p.y), ends: [axisLabel(VISITS[0].points[0].x), axisLabel(VISITS[0].points[VISITS[0].points.length - 1].x)] } },
		{ id: 'down-good', label: 'کاهشِ خوب', props: { label: 'نرخ پرش', value: 0.38, previous: 0.45, format: 'percent', better: 'down' } },
		{ id: 'duration', label: 'مدت، بدون دورهٔ قبل', props: { label: 'میانگین زمان بازدید', value: 125, previous: null, format: 'duration' } }
	]
};

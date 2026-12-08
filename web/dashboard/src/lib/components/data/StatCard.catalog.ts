import type { CatalogEntry } from '../catalog';
import StatCard from './StatCard.svelte';
import { VISITS } from './fixtures';

export const entry: CatalogEntry = {
	id: 'stat-card',
	kind: 'component',
	surface: 'dashboard',
	version: '1.1.0',
	title: 'کارت آمار',
	summary: 'One headline number with its change against the previous period, in words and an arrow; optional sparkline.',
	component: StatCard,
	props: [
		{ name: 'label', type: 'string', required: true, doc: 'What the number is.' },
		{ name: 'value', type: 'number', required: true, doc: 'This period.' },
		{ name: 'previous', type: 'number | null', doc: 'The previous period (Bazdid compare); null hides the change.' },
		{ name: 'format', type: 'ValueFormat', doc: 'number | percent | duration | rial | compact.' },
		{ name: 'better', type: "'up' | 'down'", doc: 'Which direction is good; colours the change.' },
		{ name: 'series', type: 'number[]', doc: 'Daily values for a sparkline.' },
		{ name: 'hint', type: 'string', doc: 'A short note under the change.' },
		{ name: 'compare', type: 'boolean', doc: 'Show the change against the previous period (default on); off for a balance.' }
	],
	variants: ['plain', 'with sparkline'],
	slots: [],
	reads: ['--color-surface-raised', '--color-border-default', '--color-state-success', '--color-state-danger', '--color-text-muted', '--radius-card'],
	data: { shape: 'scalar', fields: 'value: number; previous: number | null', source: 'bazdid.Overview.totals / previous' },
	phone: 'Container query under 14rem: the sparkline moves under the number.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'up', label: 'افزایش با خط روند', props: { label: 'بازدیدکنندگان', value: 2086, previous: 1740, series: VISITS[0].points.map((p) => p.y) } },
		{ id: 'down-good', label: 'کاهشِ خوب', props: { label: 'نرخ پرش', value: 0.38, previous: 0.45, format: 'percent', better: 'down' } },
		{ id: 'duration', label: 'مدت، بدون دورهٔ قبل', props: { label: 'میانگین زمان بازدید', value: 125, previous: null, format: 'duration' } }
	]
};

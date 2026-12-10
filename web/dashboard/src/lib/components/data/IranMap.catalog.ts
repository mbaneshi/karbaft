import type { CatalogEntry } from '../catalog';
import IranMap from './IranMap.svelte';
import { PLACES } from './fixtures';

export const entry: CatalogEntry = {
	id: 'iran-map',
	kind: 'component',
	surface: 'dashboard',
	version: '1.1.0',
	title: 'نقشهٔ ایران',
	summary: 'Province-level choropleth from a ranking keyed by ISO 3166-2 code; five steps of one hue; vendored Natural Earth paths.',
	component: IranMap,
	props: [
		{ name: 'title', type: 'string', required: true, doc: 'Chart title; also the value column heading.' },
		{ name: 'description', type: 'string', doc: 'One line under the title.' },
		{ name: 'data', type: 'Rank[]', required: true, doc: 'key = ISO 3166-2 (IR-00 … IR-30); repeated keys are summed; empty or foreign keys stay in the table only.' },
		{ name: 'format', type: 'ValueFormat', doc: 'How values print.' }
	],
	variants: ['choropleth'],
	slots: [],
	reads: ['--color-data-series-1 (sequential steps via color-mix)', '--color-data-none', '--color-surface-raised', '--color-text-default'],
	data: { shape: 'ranking', fields: 'Rank { key: ISO 3166-2 province, value }', source: 'bazdid.Report<PlaceRow> (province, visitors)' },
	phone: 'Scales to the container width (max 560 px); the step legend wraps.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'One tab stop; arrows walk the provinces with data, largest first, and announce name and value. Hover shows any province with its number or «بدون داده» (no native SVG title tooltip).',
	fixtures: [
		{ id: 'visitors', label: 'بازدیدکنندگان بر پایهٔ استان', props: { title: 'بازدیدکنندگان', description: 'بر پایهٔ استان، ۳۰ روز گذشته', data: PLACES } },
		{ id: 'empty', label: 'بدون داده', props: { title: 'بازدیدکنندگان', data: [] } }
	]
};

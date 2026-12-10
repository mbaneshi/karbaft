import type { CatalogEntry } from '../catalog';
import WorldMap from './WorldMap.svelte';
import { COUNTRY_VISITS } from './fixtures';

export const entry: CatalogEntry = {
	id: 'world-map',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نقشهٔ جهان',
	summary: 'Country-level choropleth from a ranking keyed by ISO 3166-1 alpha-2; five steps of one hue; vendored Natural Earth 1:110m paths, no tiles.',
	component: WorldMap,
	props: [
		{ name: 'title', type: 'string', required: true, doc: 'Chart title; also the value column heading.' },
		{ name: 'description', type: 'string', doc: 'One line under the title.' },
		{ name: 'data', type: 'Rank[]', required: true, doc: 'key = ISO 3166-1 alpha-2 (IR, US, …); repeated keys are summed; empty or unknown keys stay in the table only.' },
		{ name: 'format', type: 'ValueFormat', doc: 'How values print.' }
	],
	variants: ['choropleth'],
	slots: [],
	reads: ['--color-data-series-1 (sequential steps via color-mix)', '--color-data-none', '--color-surface-raised', '--color-text-default'],
	data: { shape: 'ranking', fields: 'Rank { key: ISO 3166-1 alpha-2 country, value }', source: 'bazdid.Report<PlaceRow> (country, views)' },
	phone: 'Scales to the container width (max 880 px); the step legend wraps.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'One tab stop; arrows walk the countries with data, largest first, and announce name and value. Hover shows any country with its number or «بدون داده».',
	fixtures: [
		{ id: 'visits', label: 'بازدید بر پایهٔ کشور', props: { title: 'بازدید', description: 'بر پایهٔ کشور، ۳۰ روز گذشته', data: COUNTRY_VISITS } },
		{ id: 'empty', label: 'بدون داده', props: { title: 'بازدید', data: [] } }
	]
};

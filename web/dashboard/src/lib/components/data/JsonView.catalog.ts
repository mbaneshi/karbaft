import type { CatalogEntry } from '../catalog';
import JsonView from './JsonView.svelte';
import { SAMPLE_JSON } from './fixtures';

export const entry: CatalogEntry = {
	id: 'json-view',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نمایش JSON',
	summary: 'A JSON value as a collapsible tree (native details/summary); laid out LTR with Latin digits, as code.',
	component: JsonView,
	props: [
		{ name: 'value', type: 'unknown', required: true, doc: 'Any JSON value.' },
		{ name: 'label', type: 'string', doc: 'Accessible name of the tree.' },
		{ name: 'open', type: 'number', doc: 'Levels open at first (default 1).' }
	],
	variants: ['tree'],
	slots: [],
	reads: ['--kit-color-surface-sunken', '--color-border-default', '--color-text-brand', '--kit-color-text-muted'],
	data: { shape: 'records', fields: 'any JSON value (a json column, an event payload)', source: 'daftar.Cell value of kind json' },
	phone: 'Scrolls sideways inside its box when a line is too long.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'Every branch is a native summary: Tab reaches it, Enter or Space opens and closes it.',
	fixtures: [
		{ id: 'object', label: 'یک شیء', props: { value: SAMPLE_JSON, label: 'دادهٔ نمونه' } },
		{ id: 'deep', label: 'همه باز', props: { value: SAMPLE_JSON, label: 'دادهٔ نمونه، باز', open: 3 } }
	]
};

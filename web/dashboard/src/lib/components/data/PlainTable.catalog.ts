import type { CatalogEntry } from '../catalog';
import PlainTable from './PlainTable.svelte';

const DAYS = {
	"keyLabel": "روز",
	"measures": [
		{
			"key": "calls",
			"label": "تماس"
		},
		{
			"key": "messages",
			"label": "پیام"
		}
	],
	"rows": [
		{
			"key": "2026-12-08",
			"label": "۱۷ آذر",
			"values": {
				"calls": 0,
				"messages": 2
			}
		},
		{
			"key": "2026-12-07",
			"label": "۱۶ آذر",
			"values": {
				"calls": 3,
				"messages": null
			}
		},
		{
			"key": "2026-12-06",
			"label": "۱۵ آذر",
			"values": {
				"calls": 1,
				"messages": 0
			}
		}
	]
};

export const entry: CatalogEntry = {
	id: 'plain-table',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'جدول ساده',
	summary: 'A few rows in the order given, all of them, with no tools; a missing number reads as unknown, never as zero. Longer lists are a DataTable.',
	component: PlainTable,
	props: [
		{ name: 'label', type: 'string', required: true, doc: "The table's name for assistive technology." },
		{ name: 'keyLabel', type: 'string', required: true, doc: 'Heading of the first column.' },
		{ name: 'measures', type: '{ key, label, format? }[]', required: true, doc: 'The number columns.' },
		{ name: 'dimensions', type: '{ key, label }[]', doc: 'Text columns after the first.' },
		{ name: 'rows', type: '{ key, label?, values, text? }[]', required: true, doc: 'Drawn as given; a null value is unknown.' }
	],
	variants: ['table'],
	slots: [],
	reads: ['--font-size-sm', '--color-text-muted', '--color-border-default', '--color-border-strong', '--color-surface-default', '--color-focus-ring'],
	data: { shape: 'table', fields: 'rows in their own order', source: 'crm.sales_activity days and weeks' },
	phone: 'Stays a table. A wide one scrolls inside itself with the first column in place.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'No stop of its own, except when it scrolls: then one, and the arrow keys scroll it.',
	fixtures: [{ id: 'days', label: 'روزها', props: { label: 'روزها', ...DAYS } }]
};

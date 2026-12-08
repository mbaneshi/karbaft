import { PROBLEMS as DAFTAR_PROBLEMS } from '$lib/messages/daftar';
import type { CatalogEntry } from '../catalog';
import { CASES, SALES } from './fixtures';
import ListDetail from './ListDetail.svelte';
import { PATTERN_ERRORS } from './errors';

export const entry: CatalogEntry = {
	id: 'list-detail',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'فهرست و جزئیات',
	summary:
		'One entity as a searchable, filterable, keyset-paged data table; Enter or a click opens the row in a sheet with every field, foreign-key links, reveal for masked fields and the row history; edit and create open the entity form pattern in the same sheet.',
	component: ListDetail,
	props: [
		{ name: 'entity', type: 'EntityDescription', required: true, doc: 'Labels, columns (with masks and foreign keys), title column, form fields or schema, and command names.' },
		{ name: 'load', type: 'ListLoader', required: true, doc: '(TableQuery, search) → page; the cursor stays opaque.' },
		{ name: 'loadRow', type: 'RowLoader', doc: 'The detail row by key; without it the list row is shown.' },
		{ name: 'loadHistory', type: 'HistoryLoader', doc: 'The row history (Daftar RowHistory items).' },
		{ name: 'reveal', type: 'Revealer', doc: 'Given only when the person may reveal; the server checks and audits.' },
		{ name: 'link', type: 'Linker', doc: 'Where a foreign-key value leads.' },
		{ name: 'loadValue', type: 'ValueLoader', doc: 'Given only when the person may edit: the full data and version for the form.' },
		{ name: 'run', type: 'CommandRunner', doc: 'Runs a command by name (default for the form: POST /v1/commands/{name}).' },
		{ name: 'q / filters / visible', type: 'string / Filter[] / string[] (bindable)', doc: 'The applied search, filters and visible columns (for export).' },
		{ name: 'openKey', type: 'string', doc: 'A row to open on arrival (foreign-key links).' },
		{ name: 'pageSize', type: 'number', doc: 'Rows per page.' },
		{ name: 'idPrefix', type: 'string', doc: 'Keeps element ids unique when two lists share a page.' }
	],
	variants: ['read-only', 'editable', 'with reveal'],
	slots: ['actions: extra toolbar buttons (export)'],
	reads: ['--color-surface-raised', '--color-border-default', '--color-state-success', '--color-state-danger', '--kit-color-text-muted', '--kit-size-touch', '--kit-font-size-sm', '--kit-font-size-md', '--space-gap-stack', '--space-gap-inline'],
	data: {
		shape: 'records',
		fields: 'Row { key, version, cells } per page { rows, next }; detail Row; HistoryEntry[]; reveal → value',
		source: 'daftar.BrowsePage, daftar.Row, daftar.RowHistory, daftar.RevealResponse'
	},
	operations: {
		commands: [
			{ name: 'entity.commands.create', input: '{ data }', output: '{ id, version }' },
			{ name: 'entity.commands.update', input: '{ id, data, version }', output: '{ version }' },
			{ name: 'entity.commands.delete', input: '{ id, version }', output: '{}' }
		],
		errors: [...PATTERN_ERRORS, ...['data.table_not_found', 'data.row_not_found', 'data.forbidden'].map((code) => ({ code, message: DAFTAR_PROBLEMS[code] }))]
	},
	phone: 'The table turns rows into cards under 40rem; the detail sheet comes up from the bottom under 768px; search and toolbar wrap.',
	motion: { none: 'The sheet appears without sliding.', full: 'The sheet slides in (kit overlay motion); nothing else moves.' },
	permissions: [],
	keyboard:
		'Tab order: search, toolbar (filters, columns, create), the grid (one tab stop), pager. Enter on a row opens the detail sheet (focus trapped, Escape closes and returns focus). In the sheet: Edit, then the form; Save submits; a server field error is announced and focus moves to that field.',
	fixtures: [
		{ id: 'sales', label: 'فروشگاه: سفارش‌ها با مبلغ ریالی', props: { ...SALES, idPrefix: 'sales-' } },
		{ id: 'case', label: 'دفتر حقوقی: پرونده‌ها با تاریخ جلسه', props: { ...CASES, idPrefix: 'case-' } }
	]
};

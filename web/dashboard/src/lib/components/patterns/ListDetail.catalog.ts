import { PROBLEMS as DAFTAR_PROBLEMS } from '$lib/messages/daftar';
import type { CatalogEntry } from '../catalog';
import { CASES, SALES } from './fixtures';
import ListDetail from './ListDetail.svelte';
import { PATTERN_ERRORS } from './errors';

export const entry: CatalogEntry = {
	id: 'list-detail',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.1.0',
	title: 'فهرست و جزئیات',
	summary:
		'One entity as a searchable, filterable, keyset-paged data table; Enter or a click opens the row in a sheet with every field, foreign-key links, reveal for masked fields and the row history; edit and create open the entity form pattern in the same sheet.',
	component: ListDetail,
	definition: 'list-detail',
	variants: ['read-only', 'editable', 'with reveal'],
	slots: ['actions: extra toolbar buttons (export); the snippet receives what the list shows: the applied search, the filters and the visible columns'],
	reads: ['--color-surface-raised', '--color-border-default', '--color-state-success', '--color-state-danger', '--color-text-muted', '--size-touch', '--font-size-sm', '--font-size-md', '--space-gap-stack', '--space-gap-inline'],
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
		'Tab order: search, toolbar (filters, columns, create), the grid (one tab stop), pager. Enter on a row opens the detail sheet (focus trapped, Escape closes and returns focus), or leads to the page a document names, where the first unmasked cell is a link. In the sheet: Edit, then the form; Save submits; a server field error is announced and focus moves to that field.',
	fixtures: [
		{ id: 'sales', label: 'فروشگاه: سفارش‌ها با مبلغ ریالی', props: { ...SALES, idPrefix: 'sales-' } },
		{ id: 'case', label: 'دفتر حقوقی: پرونده‌ها با تاریخ جلسه', props: { ...CASES, idPrefix: 'case-' } }
	]
};

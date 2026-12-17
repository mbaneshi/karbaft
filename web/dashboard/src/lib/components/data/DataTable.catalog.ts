import type { CatalogEntry } from '../catalog';
import DataTable from './DataTable.svelte';
import { emptyLoader, failing, LEAD_COLUMNS, loading, memoryLoader, revealSlot } from './fixtures';

export const entry: CatalogEntry = {
	id: 'data-table',
	kind: 'component',
	surface: 'dashboard',
	version: '1.1.0',
	title: 'جدول داده',
	summary: 'Rows from a keyset-paged source: sort, typed filter chips, column picker, sticky first column, selection, masked cells with a reveal slot, and cards on phones.',
	component: DataTable,
	props: [
		{ name: 'label', type: 'string', required: true, doc: 'Accessible name of the grid.' },
		{ name: 'columns', type: 'TableColumn[]', required: true, doc: 'Key, label, kind, sortable, mask; `fromDaftar()` maps the Daftar catalogue.' },
		{ name: 'load', type: 'Loader', required: true, doc: 'Gets a TableQuery (opaque `after` cursor, sort, filters, columns) and returns rows and `next`.' },
		{ name: 'pageSize', type: 'number', doc: 'Rows per page (Daftar: default 50, max 200).' },
		{ name: 'visible', type: 'string[] (bindable)', doc: 'Visible column keys; hidden-mask columns start hidden.' },
		{ name: 'sort / desc', type: 'string / boolean (bindable)', doc: 'Sort column and direction; header clicks cycle asc → desc → none.' },
		{ name: 'filters', type: 'Filter[] (bindable)', doc: 'Typed filters (Daftar FilterOp), shown as removable chips.' },
		{ name: 'selectable / selected', type: 'boolean / string[] (bindable)', doc: 'Row selection by key, kept across pages.' },
		{ name: 'reload', type: 'number', doc: 'Raise it to fetch the current page again, keeping page and sort.' },
		{ name: 'tools', type: 'boolean', doc: 'The filter and column controls (default on); off when the loader cannot filter.' },
		{ name: 'onrowopen', type: '(row: Row) => void', doc: 'Enter on a cell opens the row (list → detail).' }
	],
	variants: ['plain', 'selectable', 'with reveal slot'],
	slots: ['reveal({ row, column }): shown in a masked cell', 'empty: replaces the empty state when nothing matches and no filter is set (the screen\'s own text and "new" action)'],
	reads: ['--color-surface-raised', '--color-border-default', '--color-text-default', '--color-focus-ring', '--color-surface-sunken/hover/selected', '--size-touch', '--radius-card', '--radius-control'],
	data: {
		shape: 'records',
		fields: 'Row { key, version, cells: Record<column, Cell> } where Cell is value | masked | hidden; page { rows, next }',
		source: 'daftar.BrowsePage'
	},
	phone: 'Container query under 40rem: every row becomes a card (first column as the title, the rest as label/value pairs); sortable headers become a row of sort chips.',
	motion: { none: 'No animation; the loading state dims rows and shows skeletons without shimmer.', full: 'Skeleton shimmer while the first page loads; nothing else moves.' },
	permissions: [],
	keyboard: 'One tab stop. Arrows move between cells, Left/Right follow the reading direction (RTL: Left is the next column). Home/End: first/last cell in the row; Ctrl+Home/End: grid corners. A cell holding a control focuses the control (sort button, checkbox, reveal). Enter on a cell calls onrowopen.',
	fixtures: [
		{
			id: 'leads',
			label: 'سرنخ‌ها با پوشش، انتخاب و صفحه‌بندی',
			props: { label: 'سرنخ‌ها', columns: LEAD_COLUMNS, load: memoryLoader(), pageSize: 8, selectable: true, reveal: revealSlot }
		},
		{ id: 'loading', label: 'در حال بارگذاری', props: { label: 'سرنخ‌ها (بارگذاری)', columns: LEAD_COLUMNS, load: loading } },
		{ id: 'empty', label: 'بدون ردیف', props: { label: 'سرنخ‌ها (خالی)', columns: LEAD_COLUMNS, load: emptyLoader } },
		{ id: 'error', label: 'خطا', props: { label: 'سرنخ‌ها (خطا)', columns: LEAD_COLUMNS, load: failing } }
	]
};

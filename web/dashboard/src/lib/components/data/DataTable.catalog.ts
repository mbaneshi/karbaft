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
	definition: 'data-table',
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

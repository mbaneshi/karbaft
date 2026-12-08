import type { CatalogEntry } from '../catalog';
import HistoryDiff from './HistoryDiff.svelte';
import { HISTORY, HISTORY_COLUMNS } from './fixtures';

export const entry: CatalogEntry = {
	id: 'history-diff',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'تاریخچه و تفاوت‌ها',
	summary: "A row's versions newest first, each with event, actor and Jalali time, and the fields that changed; masked fields are named, never shown.",
	component: HistoryDiff,
	props: [
		{ name: 'items', type: 'HistoryEntry[]', required: true, doc: 'Daftar RowHistory items, any order.' },
		{ name: 'columns', type: 'Record<field, { label?, kind? }>', doc: 'Labels and kinds from the catalogue.' },
		{ name: 'title', type: 'string', doc: 'Accessible name of the list.' }
	],
	variants: ['timeline'],
	slots: [],
	reads: ['--color-surface-raised', '--color-border-default', '--color-state-success', '--color-state-danger', '--kit-color-text-muted', '--radius-card'],
	data: { shape: 'records', fields: 'HistoryEntry { version, at, actor, event, event_seq, cells }', source: 'daftar.RowHistory' },
	phone: 'Container query under 30rem: before and after stack under the field name with their own captions.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'lead', label: 'سه نسخه', props: { items: HISTORY, columns: HISTORY_COLUMNS } },
		{ id: 'none', label: 'بدون تاریخچه', props: { items: [] } }
	]
};

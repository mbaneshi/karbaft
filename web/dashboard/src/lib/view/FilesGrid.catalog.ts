import type { CatalogEntry } from '$lib/components/catalog';
import FilesGrid from './FilesGrid.svelte';

export const entry: CatalogEntry = {
	id: 'files-grid',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'شبکهٔ فایل‌ها',
	summary: 'File tiles with preview, share link, delete and upload.',
	component: FilesGrid,
	definition: 'files-grid',
	variants: ['files'],
	slots: [],
	reads: [],
	phone: 'One tile to a row on the narrowest screens.',
	motion: { none: 'Static.', full: 'The tile border fades on hover.' },
	permissions: [],
	keyboard: 'Each tile and its menu are in the tab order; Escape closes the menu.',
	fixtures: [{ id: 'sample', label: 'نمونه', props: {} }]
};

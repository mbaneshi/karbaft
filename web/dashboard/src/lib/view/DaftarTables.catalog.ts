import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import DaftarTables from './DaftarTables.svelte';

export const entry: CatalogEntry = {
	id: 'daftar-tables',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'دفتر',
	summary: "The tables of the business as a searchable list.",
	component: DaftarTables,
	definition: 'daftar-tables',
	variants: ['tables'],
	slots: [],
	reads: ["--color-border-default", "--color-focus-ring", "--color-state-success", "--color-surface-hover", "--color-surface-raised", "--color-text-brand", "--color-text-default", "--color-text-muted", "--font-size-lg", "--font-size-md", "--font-size-sm", "--radius-card", "--radius-control", "--size-focus-ring", "--size-touch", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "Each table stacks its facts.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "The search, then each table as one link.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { list: SAMPLE.catalogue, who: SAMPLE.me } }]
};

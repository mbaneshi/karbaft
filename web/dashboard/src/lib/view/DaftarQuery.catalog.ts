import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import DaftarQuery from './DaftarQuery.svelte';

export const entry: CatalogEntry = {
	id: 'daftar-query',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پرس‌وجوی دفتر',
	summary: "A box for one read-only query and its result.",
	component: DaftarQuery,
	definition: 'daftar-query',
	variants: ['query'],
	slots: [],
	reads: ["--color-state-warning", "--color-text-muted", "--font-size-lg", "--font-size-sm", "--size-measure-text", "--space-gap-inline", "--space-gap-stack"],
	phone: "The box and the table fill the width.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Control and Enter runs the query.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { who: SAMPLE.me, ask: SAMPLE.runQuery } }]
};

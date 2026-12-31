import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import GuideLessons from './GuideLessons.svelte';

export const entry: CatalogEntry = {
	id: 'guide-lessons',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'فهرست راهنماها',
	summary: "The guide's lessons as links, each with its one line.",
	component: GuideLessons,
	definition: 'guide-lessons',
	variants: ['lessons'],
	slots: [],
	reads: ["--color-text-brand", "--color-text-muted", "--font-size-lg", "--space-gap-stack"],
	phone: "One column.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each lesson is a link.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { load: SAMPLE.modules } }]
};

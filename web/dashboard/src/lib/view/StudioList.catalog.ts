import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import StudioList from './StudioList.svelte';

export const entry: CatalogEntry = {
	id: 'studio-list',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'استودیو',
	summary: "Every carousel of the site, and the way to start one.",
	component: StudioList,
	definition: 'studio-list',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-surface-raised", "--color-text-muted", "--radius-card", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "One row under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Links in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { modulesOf: SAMPLE.modules, entities: SAMPLE.listEntities, insert: SAMPLE.createEntity } }]
};

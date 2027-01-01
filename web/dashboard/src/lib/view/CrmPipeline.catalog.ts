import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import CrmPipeline from './CrmPipeline.svelte';

export const entry: CatalogEntry = {
	id: 'crm-pipeline',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'برد فروش',
	summary: "One column per stage; a card moves by its stage list.",
	component: CrmPipeline,
	definition: 'crm-pipeline',
	variants: ['pipeline'],
	slots: [],
	reads: ["--color-border-default", "--color-surface-raised", "--color-surface-sunken", "--color-text-muted", "--font-size-md", "--font-size-sm", "--radius-card", "--space-gap-stack", "--space-inset-card"],
	phone: "One column under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each button, link and stage list is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { read: SAMPLE.crmInfo, rows: SAMPLE.listAll, update: SAMPLE.updateEntity, mayOpen: SAMPLE.noWindow } }]
};

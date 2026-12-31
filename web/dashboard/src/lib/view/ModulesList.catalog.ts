import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import ModulesList from './ModulesList.svelte';

export const entry: CatalogEntry = {
	id: 'modules-list',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'بخش‌های سایت',
	summary: "One card per part, with its switch.",
	component: ModulesList,
	definition: 'modules-list',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-surface-raised", "--color-text-muted", "--font-size-sm", "--radius-card", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "One card under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each switch, link and button is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { reload: SAMPLE.reload, land: SAMPLE.reload, list: SAMPLE.listParts, send: SAMPLE.runCommand } }]
};

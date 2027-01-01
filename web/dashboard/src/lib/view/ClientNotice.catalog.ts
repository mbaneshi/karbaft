import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import ClientNotice from './ClientNotice.svelte';

export const entry: CatalogEntry = {
	id: 'client-notice',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پیام به مشتری‌ها',
	summary: "One message to several clients, previewed and confirmed once.",
	component: ClientNotice,
	definition: 'client-notice',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-surface-raised", "--color-text-muted", "--font-size-sm", "--radius-card", "--space-gap-section", "--space-gap-stack", "--space-inset-card"],
	phone: "One field under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "A form; every field is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { run: SAMPLE.runCommand } }]
};

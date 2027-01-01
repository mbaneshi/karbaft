import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import ChargesSetup from './ChargesSetup.svelte';

export const entry: CatalogEntry = {
	id: 'charges-setup',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'راه‌اندازی شارژ',
	summary: "Units by number, then leases from a pasted table with a fault for each line.",
	component: ChargesSetup,
	definition: 'charges-setup',
	variants: ['setup'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-surface-raised", "--color-text-default", "--radius-control", "--space-gap-inline"],
	phone: "The number fields wrap.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each field and button is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { list: SAMPLE.listUpTo, send: SAMPLE.run } }]
};

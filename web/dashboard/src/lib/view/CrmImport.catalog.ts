import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import CrmImport from './CrmImport.svelte';

export const entry: CatalogEntry = {
	id: 'crm-import',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'ورود کسب‌وکارها از فایل',
	summary: "A CSV file, its preview with the duplicate rule, then the import.",
	component: CrmImport,
	definition: 'crm-import',
	variants: ['import'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-surface-raised", "--color-text-muted", "--font-size-lg", "--font-size-sm", "--radius-card", "--space-gap-stack"],
	phone: "The preview table scrolls inside the page.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "The file picker, each box and the button are in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { info: SAMPLE.crmInfo, businesses: SAMPLE.listAll, create: SAMPLE.createEntity } }]
};

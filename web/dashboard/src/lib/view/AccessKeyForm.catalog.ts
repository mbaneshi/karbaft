import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import AccessKeyForm from './AccessKeyForm.svelte';

export const entry: CatalogEntry = {
	id: 'access-key-form',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'کلید تازه',
	summary: "A new access key: its name, what it reaches, and the key shown once.",
	component: AccessKeyForm,
	definition: 'access-key-form',
	variants: ['form'],
	slots: [],
	reads: [],
	phone: "One field to a row.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each field and the create button are in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { typesOf: SAMPLE.mcpTypes, namesOf: SAMPLE.apiNames, make: SAMPLE.createKey, makeForProgram: SAMPLE.createKey } }]
};

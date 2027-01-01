import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import ClosingForm from './ClosingForm.svelte';

export const entry: CatalogEntry = {
	id: 'closing-form',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'بستنِ روز',
	summary: "A day, or a run of days, closed or specially open: the dates, the kind, and for whom.",
	component: ClosingForm,
	definition: 'closing-form',
	variants: ['form'],
	slots: [],
	reads: ["--color-state-danger", "--space-gap-section", "--space-gap-stack"],
	phone: "One field to a row.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each field and the save button are in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { list: SAMPLE.listEntities, send: SAMPLE.createEntity, dayOf: SAMPLE.closingDay } }]
};

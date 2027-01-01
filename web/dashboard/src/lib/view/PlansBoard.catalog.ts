import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import PlansBoard from './PlansBoard.svelte';

export const entry: CatalogEntry = {
	id: 'plans-board',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'طرح‌ها',
	summary: "The plans end users buy, and the purchases.",
	component: PlansBoard,
	definition: 'plans-board',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-state-success", "--color-surface-raised", "--color-text-default", "--color-text-muted", "--font-size-lg", "--font-size-sm", "--radius-card", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "One card under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Tabs, then each card's buttons in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { listOf: SAMPLE.plans, boughtOf: SAMPLE.purchases, save: SAMPLE.savePlan, refundOf: SAMPLE.refundPurchase } }]
};

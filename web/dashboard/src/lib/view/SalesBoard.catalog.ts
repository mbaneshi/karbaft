import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import SalesBoard from './SalesBoard.svelte';

export const entry: CatalogEntry = {
	id: 'sales-board',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'میز فروش',
	summary: "Every deal in one table, with today's calls and the stages.",
	component: SalesBoard,
	definition: 'sales-board',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-surface-raised", "--color-text-muted", "--font-size-sm", "--radius-card", "--size-touch", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "A card per deal, ten at a time.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Filters, rows and buttons are in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { read: SAMPLE.crmInfo, entities: SAMPLE.listAll, paymentsOf: SAMPLE.payments, offersOf: SAMPLE.offers, closedOf: SAMPLE.closedBusinesses, mayOpen: SAMPLE.noWindow } }]
};

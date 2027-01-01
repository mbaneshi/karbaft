import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import ContentWeek from './ContentWeek.svelte';

export const entry: CatalogEntry = {
	id: 'content-week',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'برد هفتهٔ محتوا',
	summary: "A week of the content plan, one day under another.",
	component: ContentWeek,
	definition: 'content-week',
	variants: ['week'],
	slots: [],
	reads: ["--color-border-default", "--color-surface-raised", "--color-text-muted", "--font-size-md", "--radius-card", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "One column.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each button and link is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { weekOf: SAMPLE.loadWeek, siteOf: SAMPLE.siteInfo, lookAt: SAMPLE.look, add: SAMPLE.plan, shiftTo: SAMPLE.movePlan, remove: SAMPLE.cancelPlan, send: SAMPLE.publishNow, mayOpen: SAMPLE.noWindow } }]
};

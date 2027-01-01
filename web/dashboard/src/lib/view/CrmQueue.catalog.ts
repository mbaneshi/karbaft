import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import CrmQueue from './CrmQueue.svelte';

export const entry: CatalogEntry = {
	id: 'crm-queue',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'صف تماس',
	summary: "Drafts waiting for approval, then the settings.",
	component: CrmQueue,
	definition: 'crm-queue',
	variants: ['queue'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-surface-raised", "--color-text-muted", "--font-size-md", "--font-size-sm", "--radius-card", "--space-gap-stack", "--space-inset-card"],
	phone: "One card under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each button, link and field is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { info: SAMPLE.crmInfo, list: SAMPLE.listAll, who: SAMPLE.me, check: SAMPLE.checkOutreach, reconcile: SAMPLE.reconcileOutreach, gone: SAMPLE.closedBusinesses, accept: SAMPLE.approveOutreach, mark: SAMPLE.markSentOutreach, refuse: SAMPLE.rejectOutreach, store: SAMPLE.setOutreachSettings } }]
};

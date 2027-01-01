import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import SiteRequests from './SiteRequests.svelte';

export const entry: CatalogEntry = {
	id: 'site-requests',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'درخواست‌های سایت',
	summary: "Ask for a new site and follow each request.",
	component: SiteRequests,
	definition: 'site-requests',
	variants: ['list'],
	slots: [],
	reads: ["--color-action-primary", "--color-border-default", "--color-border-strong", "--color-focus-ring", "--color-state-danger", "--color-state-warning", "--color-surface-raised", "--color-text-default", "--color-text-muted", "--font-size-lg", "--font-size-sm", "--radius-card", "--size-focus-ring", "--size-touch", "--space-2", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "One field under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "A form, then each request's buttons in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { listOf: SAMPLE.listSiteRequests, statusOf: SAMPLE.fleetStatus, attach: SAMPLE.attachDemo, readEntity: SAMPLE.getEntity, saveEntity: SAMPLE.updateEntity, ask: SAMPLE.requestSite, command: SAMPLE.siteAction } }]
};

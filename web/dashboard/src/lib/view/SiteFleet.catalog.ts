import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import SiteFleet from './SiteFleet.svelte';

export const entry: CatalogEntry = {
	id: 'site-fleet',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'سایت‌ها و سرورها',
	summary: "Each host's sites and what needs a person.",
	component: SiteFleet,
	definition: 'site-fleet',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-surface-raised", "--color-text-muted", "--font-size-sm", "--radius-card", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "One host under another; its table scrolls.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Links and buttons are in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { statusOf: SAMPLE.fleetStatus, requestsOf: SAMPLE.listSiteRequests, entities: SAMPLE.listEntities, create: SAMPLE.createEntity, modulesOf: SAMPLE.modules } }]
};

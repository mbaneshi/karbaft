import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import EndUsersList from './EndUsersList.svelte';

export const entry: CatalogEntry = {
	id: 'end-users-list',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'اعضای سایت',
	summary: "The members with masked phones, a search and erase on request.",
	component: EndUsersList,
	definition: 'end-users-list',
	variants: ['list'],
	slots: [],
	reads: ["--color-text-muted", "--font-size-sm", "--space-gap-inline", "--space-gap-stack"],
	phone: "The search line stays one line; each row is a card.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "The search is a form; a row opens with Enter.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { who: SAMPLE.me, list: SAMPLE.endUsers, erasure: SAMPLE.eraseEndUser, info: SAMPLE.siteInfo } }]
};

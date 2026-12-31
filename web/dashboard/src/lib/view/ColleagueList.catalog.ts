import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import ColleagueList from './ColleagueList.svelte';

export const entry: CatalogEntry = {
	id: 'colleague-list',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'همکاران',
	summary: "The dashboard's users, their roles and their sign-in links.",
	component: ColleagueList,
	definition: 'colleague-list',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-danger", "--color-text-muted", "--font-size-md", "--font-size-sm", "--radius-card", "--size-measure-wide", "--space-gap-inline", "--space-gap-stack"],
	phone: "One person under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Every button is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { who: SAMPLE.me, list: SAMPLE.colleagues, mayOpen: SAMPLE.noWindow } }]
};

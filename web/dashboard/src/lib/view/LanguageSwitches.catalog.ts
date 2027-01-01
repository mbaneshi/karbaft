import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import LanguageSwitches from './LanguageSwitches.svelte';

export const entry: CatalogEntry = {
	id: 'language-switches',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'زبان‌های سایت',
	summary: "The main language and a switch for each other one.",
	component: LanguageSwitches,
	definition: 'language-switches',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-surface-raised", "--color-text-muted", "--font-size-lg", "--font-size-sm", "--radius-card", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "One card under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each switch and link is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { read: SAMPLE.getSettings, save: SAMPLE.putSettings } }]
};

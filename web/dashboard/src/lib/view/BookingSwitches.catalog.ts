import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import BookingSwitches from './BookingSwitches.svelte';

export const entry: CatalogEntry = {
	id: 'booking-switches',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'تنظیمات نوبت‌دهی',
	summary: "The weekly hours and the booking switches.",
	component: BookingSwitches,
	definition: 'booking-switches',
	variants: ['list'],
	slots: [],
	reads: ["--color-state-danger", "--color-text-muted", "--space-gap-stack"],
	phone: "One field under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "A form; every field is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { read: SAMPLE.apptInfo, readRow: SAMPLE.loadSettings, keep: SAMPLE.saveSettings, overview: SAMPLE.siteOverview, run: SAMPLE.runCommand } }]
};

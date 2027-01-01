import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import AppointmentsDay from './AppointmentsDay.svelte';

export const entry: CatalogEntry = {
	id: 'appointments-day',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'برد نوبت‌ها',
	summary: "A day of bookings by provider.",
	component: AppointmentsDay,
	definition: 'appointments-day',
	variants: ['day'],
	slots: [],
	reads: ["--color-border-default", "--color-surface-raised", "--color-text-default", "--color-text-muted", "--font-size-lg", "--radius-card", "--space-gap-inline", "--space-gap-section", "--space-gap-stack", "--space-inset-card"],
	phone: "One column under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "The day picker and each button are in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { read: SAMPLE.apptInfo, dayOf: SAMPLE.loadDay, ahead: SAMPLE.loadUpcoming, send: SAMPLE.setStatus, mayOpen: SAMPLE.noWindow } }]
};

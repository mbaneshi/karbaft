import type { CatalogEntry } from './catalog';
import DatePicker from './DatePicker.svelte';

export const entry: CatalogEntry = {
	id: 'date-picker',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'انتخاب روز (جلالی)',
	summary: 'One Jalali day. The value is a Gregorian `YYYY-MM-DD` (or null), as the API speaks; the person only ever sees the Jalali date.',
	component: DatePicker,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'Unique on the page.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label.' },
		{ name: 'value', type: 'string | null', doc: 'Bindable; Gregorian `YYYY-MM-DD`.' },
		{ name: 'min / max', type: 'string', doc: 'The first and last day that can be picked (Gregorian).' },
		{ name: 'hint / error', type: 'string', doc: 'Help and the error under the field.' },
		{ name: 'required', type: 'boolean', doc: 'Marks the label.' }
	],
	variants: ['empty', 'chosen'],
	slots: [],
	reads: ['--color-border-default', '--color-text-muted', '--radius-control', '--size-touch'],
	phone: 'Full width; the calendar opens as a popover.',
	motion: { none: 'The calendar appears at once.', full: 'The calendar fades in.' },
	permissions: [],
	keyboard: 'Enter opens the calendar; arrows move by day and week; Enter picks; Escape closes.',
	fixtures: [
		{ id: 'empty', label: 'خالی', props: { id: 'cat-dp-empty', label: 'تاریخ نوبت' } },
		{ id: 'chosen', label: 'انتخاب‌شده', props: { id: 'cat-dp-chosen', label: 'تاریخ نوبت', value: '2026-03-21' } }
	]
};

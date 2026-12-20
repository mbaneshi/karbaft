import type { CatalogEntry } from './catalog';
import JalaliCalendar from './JalaliCalendar.svelte';

export const entry: CatalogEntry = {
	id: 'jalali-calendar',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'تقویم جلالی',
	summary: 'A Jalali month grid, built in-house (ADR 0021). It shows one picked day or a range; the date pickers open it in a popover. Values are Gregorian `YYYY-MM-DD`.',
	component: JalaliCalendar,
	props: [
		{ name: 'label', type: 'string', required: true, doc: 'The accessible name of the grid.' },
		{ name: 'onselect', type: '(iso: string) => void', required: true, doc: 'Called with the picked day.' },
		{ name: 'value', type: 'string | null', doc: 'The picked day (single mode).' },
		{ name: 'rangeStart / rangeEnd', type: 'string | null', doc: 'The picked range (range mode).' },
		{ name: 'min / max', type: 'string', doc: 'Days outside are shown and cannot be picked.' }
	],
	variants: ['single day', 'range'],
	slots: [],
	reads: ['--color-surface-inverse', '--color-text-on-inverse', '--color-surface-selected', '--color-surface-hover', '--color-border-default', '--radius-control', '--size-touch'],
	phone: 'Seven columns at every width; each day keeps a 44 px target.',
	motion: { none: 'The month changes at once.', full: 'The month changes at once.' },
	permissions: [],
	keyboard:
		'Arrows follow the reading direction (in RTL, Arrow Left is the next day); Up and Down move a week; Home and End go to the ends of the week; Page Up and Down move a month, with Shift a year; Enter or Space picks.',
	fixtures: [
		{ id: 'single', label: 'یک روز', props: { label: 'تاریخ نوبت', value: '2026-03-25', onselect: () => {} } },
		{ id: 'range', label: 'بازه، با کف و سقف', props: { label: 'بازهٔ گزارش', rangeStart: '2026-03-23', rangeEnd: '2026-03-28', min: '2026-03-21', max: '2026-04-10', onselect: () => {} } }
	]
};

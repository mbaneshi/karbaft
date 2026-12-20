import type { CatalogEntry } from './catalog';
import DateRangePicker from './DateRangePicker.svelte';

export const entry: CatalogEntry = {
	id: 'date-range-picker',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'انتخاب بازهٔ روز (جلالی)',
	summary: 'A Jalali day range: the first pick is the start, the second the end (swapped if earlier). Days are Gregorian `YYYY-MM-DD`, both inclusive.',
	component: DateRangePicker,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'Unique on the page.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label.' },
		{ name: 'value', type: 'Range', doc: 'Bindable; `{ start, end }`, each a Gregorian day or null.' },
		{ name: 'min / max', type: 'string', doc: 'The first and last day that can be picked (Gregorian).' },
		{ name: 'hint / error', type: 'string', doc: 'Help and the error under the field.' },
		{ name: 'onchange', type: '(r: Range) => void', doc: 'Called when the range is complete or cleared.' }
	],
	variants: ['empty', 'chosen'],
	slots: [],
	reads: ['--color-text-muted', '--font-size-sm', '--radius-control', '--size-touch'],
	phone: 'Full width; the calendar opens as a popover.',
	motion: { none: 'The calendar appears at once.', full: 'The calendar fades in.' },
	permissions: [],
	keyboard: 'Enter opens the calendar; arrows move by day and week; Enter picks the start, then the end; Escape closes.',
	fixtures: [
		{ id: 'empty', label: 'خالی', props: { id: 'cat-dr-empty', label: 'بازهٔ گزارش' } },
		{ id: 'chosen', label: 'انتخاب‌شده', props: { id: 'cat-dr-chosen', label: 'بازهٔ گزارش', value: { start: '2026-03-21', end: '2026-03-27' } } }
	]
};

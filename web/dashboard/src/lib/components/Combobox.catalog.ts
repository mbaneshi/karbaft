import type { CatalogEntry } from './catalog';
import Combobox from './Combobox.svelte';

const SERVICES = [
	{ value: 'checkup', label: 'معاینه' },
	{ value: 'scaling', label: 'جرم‌گیری' },
	{ value: 'filling', label: 'پر کردن دندان' },
	{ value: 'implant', label: 'ایمپلنت' }
];

export const entry: CatalogEntry = {
	id: 'combobox',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'انتخاب با جستجو',
	summary: 'One choice from a long list, filtered as you type (Bits UI combobox). With `onsearch` the caller searches elsewhere and passes the options in.',
	component: Combobox,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'Unique on the page.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label.' },
		{ name: 'options', type: 'Option[]', required: true, doc: '`{ value, label, disabled? }`.' },
		{ name: 'value', type: 'string', doc: 'Bindable.' },
		{ name: 'placeholder', type: 'string', doc: 'Default «انتخاب کنید».' },
		{ name: 'hint / error', type: 'string', doc: 'Help and the error under the field.' },
		{ name: 'required / disabled', type: 'boolean', doc: 'As on every field.' },
		{ name: 'onsearch', type: '(q: string, closed?: boolean) => void', doc: 'Search on the server: called with the typed text; with `\'\'` and `closed` when the list closes.' }
	],
	variants: ['local filter', 'server search'],
	slots: [],
	reads: ['--color-text-default', '--color-focus-ring', '--radius-control', '--size-touch'],
	phone: 'Full width; the list opens under the field.',
	motion: { none: 'The list appears at once.', full: 'The list fades in.' },
	permissions: [],
	keyboard: 'Typing filters; arrows move; Enter chooses; Escape closes.',
	fixtures: [
		{ id: 'empty', label: 'خالی', props: { id: 'cat-cb-empty', label: 'خدمت', options: SERVICES } },
		{ id: 'chosen', label: 'انتخاب‌شده', props: { id: 'cat-cb-chosen', label: 'خدمت', options: SERVICES, value: 'scaling' } }
	]
};

import type { CatalogEntry } from './catalog';
import Select from './Select.svelte';

const CITIES = [
	{ value: 'shiraz', label: 'شیراز' },
	{ value: 'tehran', label: 'تهران' },
	{ value: 'tabriz', label: 'تبریز' }
];

export const entry: CatalogEntry = {
	id: 'select',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'انتخاب از فهرست کوتاه',
	summary: 'One choice from a short list (Bits UI select, ADR 0021). For a long list use the combobox.',
	component: Select,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'Unique on the page.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label.' },
		{ name: 'options', type: 'Option[]', required: true, doc: '`{ value, label, disabled? }`.' },
		{ name: 'value', type: 'string', doc: 'Bindable; empty when nothing is chosen.' },
		{ name: 'placeholder', type: 'string', doc: 'Default «انتخاب کنید».' },
		{ name: 'hint / error', type: 'string', doc: 'Help and the error under the field.' },
		{ name: 'required / disabled', type: 'boolean', doc: 'As on every field.' },
		{ name: 'onchange', type: '(v: string) => void', doc: 'Called with the new value.' }
	],
	variants: ['empty', 'chosen', 'with error'],
	slots: [],
	reads: ['--color-text-muted', '--color-border-default', '--radius-control', '--size-touch'],
	phone: 'Full width; the list opens under the field.',
	motion: { none: 'The list appears at once.', full: 'The list fades in.' },
	permissions: [],
	keyboard: 'Enter or Space opens; arrows move; Enter chooses; Escape closes.',
	fixtures: [
		{ id: 'empty', label: 'خالی', props: { id: 'cat-sel-empty', label: 'شهر', options: CITIES } },
		{ id: 'chosen', label: 'انتخاب‌شده', props: { id: 'cat-sel-chosen', label: 'شهر', options: CITIES, value: 'shiraz' } },
		{ id: 'error', label: 'با خطا', props: { id: 'cat-sel-error', label: 'شهر', options: CITIES, required: true, error: 'یک شهر را انتخاب کنید.' } }
	]
};

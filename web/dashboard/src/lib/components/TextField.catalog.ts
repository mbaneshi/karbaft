import type { CatalogEntry } from './catalog';
import TextField from './TextField.svelte';

export const entry: CatalogEntry = {
	id: 'text-field',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'فیلد متن',
	summary: 'One line of text with its label, an optional hint and the error under it.',
	component: TextField,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'Unique on the page; ties the label, hint and error to the input.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label.' },
		{ name: 'value', type: 'string', doc: 'Bindable.' },
		{ name: 'hint', type: 'string', doc: 'One line of help under the field.' },
		{ name: 'error', type: 'string', doc: 'Shown under the field and announced; marks the input invalid.' },
		{ name: 'required', type: 'boolean', doc: 'Marks the label and the input.' },
		{ name: 'type', type: "'text' | 'email' | 'password' | 'search' | 'tel' | 'url'", doc: 'Default `text`.' }
	],
	variants: ['plain', 'with hint', 'with error'],
	slots: [],
	reads: ['--color-border-default', '--color-state-danger', '--radius-control', '--size-touch'],
	phone: 'Full width of its container.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'plain', label: 'ساده', props: { id: 'cat-tf-plain', label: 'نام کسب‌وکار', value: 'کلینیک مهر' } },
		{ id: 'hint', label: 'با راهنما', props: { id: 'cat-tf-hint', label: 'نشانی سایت', hint: 'فقط حروف لاتین و خط تیره.', required: true } },
		{ id: 'error', label: 'با خطا', props: { id: 'cat-tf-error', label: 'ایمیل', type: 'email', value: 'maryam@', error: 'این ایمیل درست نیست.' } }
	]
};

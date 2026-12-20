import type { CatalogEntry } from './catalog';
import Field from './Field.svelte';
import { inputControl } from './catalogSnippets.svelte';

export const entry: CatalogEntry = {
	id: 'field',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'قاب فیلد',
	summary: 'Label, hint and error around one control. Every kit field is built on it; a new form widget uses it to get the same wiring (the hint and the error are tied to the control, the error is announced).',
	component: Field,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'The control id; the hint is `<id>-hint` and the error `<id>-error`.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label.' },
		{ name: 'hint', type: 'string', doc: 'One line of help under the control.' },
		{ name: 'error', type: 'string', doc: 'Shown under the control with `role="alert"`.' },
		{ name: 'required', type: 'boolean', doc: 'Adds the star to the label.' }
	],
	variants: ['plain', 'with hint', 'with error'],
	slots: ['control({ id, describedby, invalid })'],
	reads: ['--color-border-default', '--color-state-danger', '--color-text-muted', '--radius-control', '--size-touch', '--space-gap-stack'],
	phone: 'Full width; label above the control.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'plain', label: 'ساده', props: { id: 'cat-fd-plain', label: 'نام', control: inputControl('مریم احمدی') } },
		{ id: 'hint', label: 'با راهنما، الزامی', props: { id: 'cat-fd-hint', label: 'کد ملی', hint: 'ده رقم، بدون خط تیره.', required: true, control: inputControl() } },
		{ id: 'error', label: 'با خطا', props: { id: 'cat-fd-error', label: 'کد ملی', error: 'کد ملی باید ده رقم باشد.', control: inputControl('12345') } }
	]
};

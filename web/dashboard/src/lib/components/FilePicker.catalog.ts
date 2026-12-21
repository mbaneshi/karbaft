import type { CatalogEntry } from './catalog';
import FilePicker from './FilePicker.svelte';

export const entry: CatalogEntry = {
	id: 'file-picker',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'انتخاب فایل',
	summary:
		"Choose one file from the device: a kit button «انتخاب فایل» and the chosen file's name, in Persian and right to left, in both colour modes. The browser's own file control stays hidden, because it speaks the browser's language and ignores the theme (#176).",
	component: FilePicker,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'The button id; the label, name, hint and error ids derive from it.' },
		{ name: 'label', type: 'string', required: true, doc: 'What the file is for, e.g. «فایل CSV».' },
		{ name: 'accept', type: 'string', doc: 'The file types offered, as the input\'s accept list.' },
		{ name: 'hint / error', type: 'string', doc: 'Below the picker; the error is announced.' },
		{ name: 'disabled', type: 'boolean', doc: 'While the chosen file is being used.' },
		{ name: 'name', type: 'string (bindable)', doc: "The chosen file's name; empty until one is chosen." },
		{ name: 'onpick', type: '(file: File | null) => void', doc: 'The chosen file; null when the dialog was left empty.' }
	],
	variants: ['empty', 'chosen', 'error'],
	slots: [],
	reads: ['--color-border-default', '--color-border-strong', '--color-surface-raised', '--color-text-muted', '--color-state-danger', '--radius-control'],
	phone: 'The button and the file name wrap onto two lines; long names break anywhere.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'One tab stop, the button; Enter or Space opens the device file dialog.',
	fixtures: [
		{ id: 'empty', label: 'هنوز فایلی انتخاب نشده', props: { id: 'fx-file-empty', label: 'فایل CSV', accept: '.csv,text/csv', hint: 'همان ستون‌هایی که ابزار پیدا کردن کسب‌وکارها می‌سازد.' } },
		{ id: 'chosen', label: 'فایل انتخاب‌شده', props: { id: 'fx-file-chosen', label: 'فایل CSV', accept: '.csv,text/csv', name: 'clinics-shiraz-1405.csv' } },
		{ id: 'error', label: 'فایل نادرست', props: { id: 'fx-file-error', label: 'فایل CSV', accept: '.csv,text/csv', name: 'empty.csv', error: 'فایل خالی است.' } }
	]
};

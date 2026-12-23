import type { CatalogEntry } from './catalog';
import NumberField from './NumberField.svelte';

export const entry: CatalogEntry = {
	id: 'number-field',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'فیلد عدد',
	summary: 'A number typed in Persian, Arabic or Latin digits, shown in Persian digits, with 44 px steppers; out-of-range values show an error on blur.',
	component: NumberField,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'Unique on the page.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label.' },
		{ name: 'value', type: 'number | null', doc: 'Bindable; null when empty or not a number.' },
		{ name: 'min / max', type: 'number', doc: 'The allowed range; the steppers stop at it.' },
		{ name: 'step', type: 'number', doc: 'Default 1.' },
		{ name: 'hint / error', type: 'string', doc: 'Help and the error under the field.' },
		{ name: 'required / disabled', type: 'boolean', doc: 'As on every field.' },
		{ name: 'steppers', type: 'boolean', doc: 'Default true. False leaves out the −/+ buttons, for a value nobody steps through, such as money.' }
	],
	variants: ['plain', 'with range', 'without steppers'],
	slots: [],
	reads: ['--color-border-default', '--color-surface-raised', '--color-surface-hover', '--radius-control', '--size-touch'],
	phone: 'Full width; the steppers keep 44 px.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'Typing edits the number; the steppers, when shown, are buttons.',
	fixtures: [
		{ id: 'plain', label: 'ساده', props: { id: 'cat-nf-plain', label: 'تعداد', value: 12 } },
		{ id: 'range', label: 'با بازه', props: { id: 'cat-nf-range', label: 'ظرفیت هر نوبت', value: 3, min: 1, max: 10, hint: 'از ۱ تا ۱۰.' } },
		{ id: 'no-steppers', label: 'بدون دکمه‌ها', props: { id: 'cat-nf-amount', label: 'مبلغ (تومان)', value: 2500000, steppers: false } }
	]
};

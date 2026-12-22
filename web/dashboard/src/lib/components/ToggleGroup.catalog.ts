import type { CatalogEntry } from './catalog';
import ToggleGroup from './ToggleGroup.svelte';

const STAGES = [
	{ value: 'new', label: 'پیدا شده', note: '۴' },
	{ value: 'called', label: 'تماس گرفتیم', note: '۷' },
	{ value: 'demo', label: 'نمایش محصول', note: '۲' },
	{ value: 'won', label: 'قرارداد بستیم', note: '۱' }
];

export const entry: CatalogEntry = {
	id: 'toggle-group',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'گروه دکمه‌های انتخابی',
	summary:
		'A group of toggle buttons for a quick filter over what is on the page (Bits UI toggle group): one pressed at a time, or several. Each button says whether it is pressed; the pressed one differs by a thicker border and its background, never by colour alone.',
	component: ToggleGroup,
	props: [
		{ name: 'label', type: 'string', required: true, doc: 'The accessible name of the group.' },
		{ name: 'items', type: '{ value: string; label: string; note?: string; disabled?: boolean }[]', required: true, doc: 'The buttons, in order; `note` is a short word after the label, such as a count.' },
		{ name: 'value', type: 'string', doc: "Bindable; the pressed button when one may be pressed, '' when none is." },
		{ name: 'values', type: 'string[]', doc: 'Bindable; the pressed buttons with `multiple`.' },
		{ name: 'multiple', type: 'boolean', doc: 'Several may be pressed.' },
		{ name: 'disabled', type: 'boolean', doc: 'Not available now.' },
		{ name: 'onchange', type: '(v: string | string[]) => void', doc: 'Called with the new value, or values with `multiple`.' }
	],
	variants: ['one at a time', 'several', 'with a disabled button'],
	slots: [],
	reads: [
		'--color-surface-raised',
		'--color-surface-hover',
		'--color-surface-selected',
		'--color-border-default',
		'--color-text-default',
		'--color-text-brand',
		'--color-text-muted',
		'--color-focus-ring',
		'--size-focus-ring',
		'--radius-pill',
		'--size-touch',
		'--font-size-sm'
	],
	phone: 'The buttons wrap onto more lines; each is a 44 px target.',
	motion: { none: 'The pressed look changes at once.', full: 'The pressed look changes at once.' },
	permissions: [],
	keyboard: 'Tab enters the group once; arrows move between buttons (right is the previous one in RTL); Space and Enter press or release.',
	fixtures: [
		{ id: 'single', label: 'یکی فشرده', props: { label: 'مرحله', items: STAGES, value: 'called' } },
		{ id: 'none', label: 'هیچ‌کدام', props: { label: 'مرحله', items: STAGES } },
		{ id: 'multiple', label: 'چند انتخاب', props: { label: 'شهر', multiple: true, values: ['shz', 'mrv'], items: [
			{ value: 'shz', label: 'شیراز' },
			{ value: 'mrv', label: 'مرودشت' },
			{ value: 'kzr', label: 'کازرون', disabled: true }
		] } }
	]
};

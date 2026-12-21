import type { CatalogEntry } from './catalog';
import Checkbox from './Checkbox.svelte';

export const entry: CatalogEntry = {
	id: 'checkbox',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'چک‌باکس',
	summary: 'A yes/no choice that is saved with its form. For a setting that applies at once use the toggle.',
	component: Checkbox,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'Unique on the page.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label; pressing it checks the box.' },
		{ name: 'checked', type: 'boolean', doc: 'Bindable.' },
		{ name: 'disabled', type: 'boolean', doc: 'Not available now.' },
		{ name: 'hint', type: 'string', doc: 'One line under the label.' },
		{ name: 'onchange', type: '(checked: boolean) => void', doc: 'Called with the new state.' }
	],
	variants: ['off', 'on', 'with hint'],
	slots: [],
	reads: ['--color-surface-inverse', '--color-text-muted', '--color-focus-ring', '--size-touch'],
	phone: 'The whole row is the 44 px target.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'Space checks and unchecks.',
	fixtures: [
		{ id: 'off', label: 'خاموش', props: { id: 'cat-ck-off', label: 'برای مشتری پیامک بفرست' } },
		{ id: 'on', label: 'روشن، با راهنما', props: { id: 'cat-ck-on', label: 'در فهرست عمومی نشان بده', checked: true, hint: 'بازدیدکنندگان این مورد را می‌بینند.' } },
		{ id: 'disabled', label: 'غیرفعال', props: { id: 'cat-ck-dis', label: 'پرداخت آنلاین', disabled: true } }
	]
};

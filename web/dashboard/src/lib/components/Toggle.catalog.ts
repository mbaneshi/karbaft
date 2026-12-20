import type { CatalogEntry } from './catalog';
import Toggle from './Toggle.svelte';

export const entry: CatalogEntry = {
	id: 'toggle',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'کلید روشن و خاموش',
	summary: 'A switch for a setting that applies at once. The state is also written in words («روشن» / «خاموش») and in the track colour, never by the knob side alone.',
	component: Toggle,
	props: [
		{ name: 'id', type: 'string', required: true, doc: 'Unique on the page.' },
		{ name: 'label', type: 'string', required: true, doc: 'The visible label.' },
		{ name: 'checked', type: 'boolean', doc: 'Bindable.' },
		{ name: 'disabled', type: 'boolean', doc: 'Not available now.' },
		{ name: 'showState', type: 'boolean', doc: 'Write the state in words (default true).' },
		{ name: 'onchange', type: '(v: boolean) => void', doc: 'Called with the new state.' }
	],
	variants: ['off', 'on', 'without the word'],
	slots: [],
	reads: ['--color-text-brand', '--color-surface-sunken', '--color-border-strong', '--radius-pill', '--size-touch', '--motion-fast'],
	phone: 'The whole row is the 44 px target.',
	motion: { none: 'The knob jumps.', full: 'The knob slides fast.' },
	permissions: [],
	keyboard: 'Space and Enter flip it.',
	fixtures: [
		{ id: 'off', label: 'خاموش', props: { id: 'cat-tg-off', label: 'نوبت‌دهی آنلاین' } },
		{ id: 'on', label: 'روشن', props: { id: 'cat-tg-on', label: 'نوبت‌دهی آنلاین', checked: true } },
		{ id: 'disabled', label: 'غیرفعال', props: { id: 'cat-tg-dis', label: 'پرداخت آنلاین', disabled: true } }
	]
};

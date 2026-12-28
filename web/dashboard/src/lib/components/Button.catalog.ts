import type { CatalogEntry } from './catalog';
import Button from './Button.svelte';
import { text } from './catalogSnippets.svelte';

export const entry: CatalogEntry = {
	id: 'button',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'دکمه',
	summary: 'An action. Four variants; `loading` keeps the width, shows a spinner and blocks a second press.',
	component: Button,
	props: [
		{ name: 'variant', type: "'primary' | 'secondary' | 'quiet' | 'danger'", doc: 'Default `secondary`; one `primary` per screen.' },
		{ name: 'loading', type: 'boolean', doc: 'The action is running: announced as busy, keeps the focus, and a press does nothing.' },
		{ name: 'icon', type: 'string', doc: 'An icon name from the kit set, before the text.' },
		{ name: 'disabled', type: 'boolean', doc: 'Not available now.' },
		{ name: 'type', type: "'button' | 'submit' | 'reset'", doc: 'Default `button`.' }
	],
	variants: ['primary', 'secondary', 'quiet', 'danger'],
	slots: ['children'],
	reads: ['--color-surface-inverse', '--color-text-on-inverse', '--color-state-danger', '--color-border-default', '--radius-control', '--size-touch', '--motion-fast'],
	phone: 'At least 44 px tall; the text never wraps below its own width.',
	motion: { none: 'Colour changes at once.', full: 'A fast colour transition on hover and press.' },
	permissions: [],
	keyboard: 'Enter and Space activate.',
	fixtures: [
		{ id: 'primary', label: 'اصلی', props: { variant: 'primary', children: text('ذخیره') } },
		{ id: 'secondary', label: 'معمولی', props: { children: text('انصراف') } },
		{ id: 'quiet', label: 'آرام، با نشانه', props: { variant: 'quiet', icon: 'plus', children: text('افزودن ردیف') } },
		{ id: 'danger', label: 'خطرناک', props: { variant: 'danger', children: text('حذف') } },
		{ id: 'loading', label: 'در حال انجام', props: { variant: 'primary', loading: true, children: text('ذخیره') } },
		{ id: 'disabled', label: 'غیرفعال', props: { disabled: true, children: text('ذخیره') } }
	]
};

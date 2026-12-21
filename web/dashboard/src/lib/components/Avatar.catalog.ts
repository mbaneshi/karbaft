import type { CatalogEntry } from './catalog';
import Avatar from './Avatar.svelte';

export const entry: CatalogEntry = {
	id: 'avatar',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نشان شخص',
	summary: "A person's initials, or a picture from the site's own origin; the initials come back if the picture fails.",
	component: Avatar,
	props: [
		{ name: 'name', type: 'string', required: true, doc: 'The initials and the accessible name come from it.' },
		{ name: 'src', type: 'string', doc: "A picture on the site's own origin." },
		{ name: 'size', type: 'number', doc: 'In rem (default 2.5).' },
		{ name: 'decorative', type: 'boolean', doc: 'Next to the visible name: hidden from screen readers.' }
	],
	variants: ['initials', 'picture'],
	slots: [],
	reads: ['--color-surface-selected', '--color-text-brand', '--font-size-sm'],
	phone: 'Fixed size.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'initials', label: 'حروف اول', props: { name: 'مریم احمدی' } },
		{ id: 'large', label: 'بزرگ', props: { name: 'علی رضایی', size: 4 } }
	]
};

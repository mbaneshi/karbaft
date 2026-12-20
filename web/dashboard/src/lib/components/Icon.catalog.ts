import type { CatalogEntry } from './catalog';
import Icon from './Icon.svelte';

export const entry: CatalogEntry = {
	id: 'icon',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نشانه',
	summary: 'One icon from the shared sprite (a vendored Phosphor subset, the same file the public site uses). Without `label` it is decorative; an unknown name renders nothing.',
	component: Icon,
	props: [
		{ name: 'name', type: 'string', required: true, doc: 'A name from `icons.ts`.' },
		{ name: 'size', type: 'number', doc: 'In px (default 20).' },
		{ name: 'label', type: 'string', doc: 'The accessible name, when the icon stands alone.' },
		{ name: 'weight', type: 'IconWeight', doc: 'Default `regular`; a weight the sprite lacks renders nothing.' }
	],
	variants: ['decorative', 'labelled'],
	slots: [],
	reads: ['currentColor'],
	phone: 'Fixed size.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'labelled', label: 'با نام', props: { name: 'calendar', label: 'تقویم' } },
		{ id: 'large', label: 'بزرگ', props: { name: 'check-circle', size: 40, label: 'انجام شد' } }
	]
};

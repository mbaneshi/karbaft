import type { CatalogEntry } from './catalog';
import Link from './Link.svelte';
import { text } from './catalogSnippets.svelte';

export const entry: CatalogEntry = {
	id: 'link',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پیوند',
	summary: 'A link in text. `external` opens a new tab with `rel="noopener noreferrer"`.',
	component: Link,
	props: [
		{ name: 'href', type: 'string', required: true, doc: 'Where it goes.' },
		{ name: 'external', type: 'boolean', doc: 'Another site: opens in a new tab.' }
	],
	variants: ['internal', 'external'],
	slots: ['children'],
	reads: ['--color-text-brand', '--color-focus-ring', '--radius-control', '--size-focus-ring'],
	phone: 'Wraps with its text.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'internal', label: 'درون داشبورد', props: { href: '#fx-internal', children: text('رفتن به تنظیمات') } },
		{ id: 'external', label: 'سایت دیگر', props: { href: 'https://karbaft.ir', external: true, children: text('سایت کاربافت') } }
	]
};

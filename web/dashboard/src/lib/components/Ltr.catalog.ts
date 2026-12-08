import type { CatalogEntry } from './catalog';
import Ltr from './Ltr.svelte';

export const entry: CatalogEntry = {
	id: 'ltr',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'متن چپ‌به‌راست',
	summary:
		'The bidi rule: a Latin identifier, code, table name or number with Latin punctuation inside Persian text, isolated and left-to-right so its punctuation stays in place.',
	component: Ltr,
	props: [
		{ name: 'text', type: 'string', required: true, doc: 'The Latin text, shown as is.' },
		{ name: 'code', type: 'boolean', doc: 'Set in the monospace face (identifiers, code).' }
	],
	variants: ['plain', 'code'],
	slots: [],
	reads: ['--font-size-sm'],
	phone: 'Inline; wraps with the surrounding text.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'code', label: 'نام جدول', props: { text: '_sqlx_migrations', code: true } },
		{ id: 'plain', label: 'شناسهٔ لاتین', props: { text: 'gpt-4o-mini' } }
	]
};

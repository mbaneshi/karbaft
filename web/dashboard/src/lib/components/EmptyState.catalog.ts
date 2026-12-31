import type { CatalogEntry } from './catalog';
import EmptyState from './EmptyState.svelte';

export const entry: CatalogEntry = {
	id: 'empty-state',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'حالت خالی',
	summary: 'What to show when a list has nothing yet: icon, title, a line of text and an optional action.',
	component: EmptyState,
	props: [
		{ name: 'title', type: 'string', doc: 'Defaults to «چیزی اینجا نیست».' },
		{ name: 'text', type: 'string', doc: 'One line of explanation.' },
		{ name: 'icon', type: 'string', doc: 'An icon name from the kit set.' }
	],
	variants: ['plain', 'with action'],
	slots: ['action'],
	reads: ['--color-border-default', '--color-border-strong', '--color-text-muted', '--radius-card'],
	phone: 'Centred; text wraps.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [{ id: 'plain', label: 'ساده', props: { title: 'هنوز پیامی نیست', text: 'وقتی فرمی پر شود، اینجا می‌آید.' } }]
};

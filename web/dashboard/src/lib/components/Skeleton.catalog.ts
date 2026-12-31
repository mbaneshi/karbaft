import type { CatalogEntry } from './catalog';
import Skeleton from './Skeleton.svelte';

export const entry: CatalogEntry = {
	id: 'skeleton',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'اسکلت بارگذاری',
	summary: 'Placeholder bars while content loads; hidden from screen readers (the caller announces loading).',
	component: Skeleton,
	props: [
		{ name: 'lines', type: 'number', doc: 'Number of bars (default 3); the last is shorter.' },
		{ name: 'height', type: 'string', doc: 'Bar height (default 1rem).' },
		{ name: 'width', type: 'string', doc: 'Bar width (default full, last 60%).' }
	],
	variants: ['lines'],
	slots: [],
	reads: ['--color-border-strong', '--color-surface-hover', '--radius-control'],
	phone: 'Full width of its container.',
	motion: { none: 'A still, half-woven row.', full: 'The weft is drawn across the upright threads.' },
	permissions: [],
	fixtures: [{ id: 'three', label: 'سه خط', props: { lines: 3 } }]
};

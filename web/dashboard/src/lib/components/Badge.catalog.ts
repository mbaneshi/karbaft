import type { CatalogEntry } from './catalog';
import Badge from './Badge.svelte';
import { text } from './catalogSnippets.svelte';

export const entry: CatalogEntry = {
	id: 'badge',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نشان وضعیت',
	summary: 'A short status word. The tone adds colour; the word itself carries the meaning.',
	component: Badge,
	props: [{ name: 'tone', type: "'neutral' | 'info' | 'success' | 'warning' | 'danger'", doc: 'Default `neutral`.' }],
	variants: ['neutral', 'info', 'success', 'warning', 'danger'],
	slots: ['children'],
	reads: ['--color-state-info', '--color-state-success', '--color-state-warning', '--color-state-danger', '--color-surface-raised', '--radius-pill'],
	phone: 'One line, as wide as its words; wraps where the place is narrower than that.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{ id: 'neutral', label: 'خنثی', props: { children: text('پیش‌نویس') } },
		{ id: 'info', label: 'خبر', props: { tone: 'info', children: text('تازه') } },
		{ id: 'success', label: 'موفق', props: { tone: 'success', children: text('منتشر شده') } },
		{ id: 'warning', label: 'هشدار', props: { tone: 'warning', children: text('در انتظار') } },
		{ id: 'danger', label: 'خطا', props: { tone: 'danger', children: text('ناموفق') } }
	]
};

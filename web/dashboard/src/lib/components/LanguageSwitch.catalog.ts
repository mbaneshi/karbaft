import type { CatalogEntry } from './catalog';
import LanguageSwitch from './LanguageSwitch.svelte';

export const entry: CatalogEntry = {
	id: 'language-switch',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'انتخاب زبان',
	summary:
		'Switches the dashboard between Persian and English (ADR 0028). Rendering it has no side effect: it reads the language of this page load; only a press stores the choice and reloads the page, so the gallery and the conformance run never press it.',
	component: LanguageSwitch,
	props: [],
	variants: ['default'],
	slots: [],
	reads: ['--radius-pill', '--space-gap-inline'],
	phone: 'Two small buttons side by side; each name is written in its own language.',
	motion: { none: 'No motion.', full: 'No motion.' },
	permissions: [],
	keyboard: 'Tab reaches the language not in use (the current one is disabled); Enter or Space switches and reloads.',
	fixtures: [{ id: 'default', label: 'فارسی و انگلیسی', props: {} }]
};

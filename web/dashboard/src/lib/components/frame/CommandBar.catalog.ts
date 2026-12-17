import type { CatalogEntry } from '../catalog';
import CommandBar from './CommandBar.svelte';

export const entry: CatalogEntry = {
	id: 'command-bar',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'رفتن سریع',
	summary: 'A search button and a Ctrl/⌘K dialog listing every screen the menu shows; typing filters by name or section.',
	component: CommandBar,
	props: [
		{ name: 'sections', type: 'MenuSection[]', required: true, doc: 'The grouped menu the signed-in user sees.' },
		{ name: 'base', type: 'string', required: true, doc: 'The dashboard base path.' }
	],
	variants: ['closed'],
	slots: [],
	reads: ['--color-surface-page', '--color-surface-selected', '--color-border-strong', '--color-focus-ring', '--size-focus-ring', '--size-touch', '--radius-control', '--color-text-muted', '--font-size-sm', '--space-gap-inline', '--space-gap-stack'],
	phone: 'The button in the top bar opens the dialog; no keyboard shortcut needed.',
	motion: { none: 'Static.', full: "The kit dialog's own motion." },
	permissions: [],
	keyboard: 'Ctrl/⌘K opens and closes; arrows move; Enter goes; Escape closes and returns focus.',
	fixtures: [{ id: 'closed', label: 'دکمهٔ جست‌وجو', props: { sections: [], base: '' } }]
};

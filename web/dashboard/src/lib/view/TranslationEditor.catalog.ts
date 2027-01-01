import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import TranslationEditor from './TranslationEditor.svelte';

export const entry: CatalogEntry = {
	id: 'translation-editor',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'ترجمه‌ها',
	summary: "The base text beside its translation, with progress.",
	component: TranslationEditor,
	definition: 'translation-editor',
	variants: ['editor'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-state-success", "--color-surface-raised", "--color-text-muted", "--font-size-sm", "--radius-card", "--radius-control", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "The two texts stack.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Tabs, the list of texts and each box are in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { settings: SAMPLE.getSettings, entities: SAMPLE.listEntities, read: SAMPLE.translationView, send: SAMPLE.setTranslation } }]
};

import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import OutboxCards from './OutboxCards.svelte';

export const entry: CatalogEntry = {
	id: 'outbox-cards',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پیام‌های نرسیده',
	summary: "Failed and undelivered messages as cards, each with what happened and whether it can be sent again.",
	component: OutboxCards,
	definition: 'outbox-cards',
	variants: ['cards'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-state-success", "--color-surface-raised", "--color-text-muted", "--font-size-sm", "--radius-card", "--space-gap-inline", "--space-gap-stack", "--space-inset-card"],
	phone: "One card to a row.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "The send-again button of each card is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { load: SAMPLE.outboxFailures, send: SAMPLE.retryOutbox } }]
};

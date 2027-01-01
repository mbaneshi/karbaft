import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import UsageFigures from './UsageFigures.svelte';

export const entry: CatalogEntry = {
	id: 'usage-figures',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'مصرف و دفتر کیف پول',
	summary: "The wallet's three figures, the spend, the prices and the ledger.",
	component: UsageFigures,
	definition: 'usage-figures',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-state-info", "--color-surface-raised", "--color-text-muted", "--font-size-lg", "--font-size-sm", "--radius-card", "--space-gap-inline", "--space-gap-section", "--space-gap-stack", "--space-inset-card"],
	phone: "The figures stack; each table row is a card.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Tables page with their buttons.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { info: SAMPLE.siteInfo, invocations: SAMPLE.aiInvocations, money: SAMPLE.wallet, ledger: SAMPLE.walletLedger } }]
};

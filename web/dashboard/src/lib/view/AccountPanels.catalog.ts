import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import AccountPanels from './AccountPanels.svelte';

export const entry: CatalogEntry = {
	id: 'account-panels',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'حساب کاربری',
	summary: "The password, the other devices, the phone and the chat link.",
	component: AccountPanels,
	definition: 'account-panels',
	variants: ['list'],
	slots: [],
	reads: ["--color-border-default", "--color-state-danger", "--color-surface-raised", "--color-text-muted", "--font-size-lg", "--font-size-md", "--font-size-sm", "--radius-card", "--space-gap-inline", "--space-gap-section", "--space-gap-stack", "--space-inset-card"],
	phone: "One card under another.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Forms; every field and button is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { who: SAMPLE.me, change: SAMPLE.changePassword, signOutAll: SAMPLE.revokeSessions, currentCodeTo: SAMPLE.requestCurrentPhoneCode, codeTo: SAMPLE.requestPhoneCode, verify: SAMPLE.verifyPhone, linksOf: SAMPLE.botLinks, issueCode: SAMPLE.issueLinkCode, revokeLink: SAMPLE.revokeBotLink } }]
};

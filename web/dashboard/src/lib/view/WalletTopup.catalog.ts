import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import WalletTopup from './WalletTopup.svelte';

export const entry: CatalogEntry = {
	id: 'wallet-topup',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'افزایش اعتبار',
	summary: 'Opens a payment for the wallet, and says what became of the one a person comes back from.',
	component: WalletTopup,
	definition: 'wallet-topup',
	variants: ['form'],
	slots: [],
	reads: [],
	phone: 'One field to a row.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'The amount and the pay button are in the tab order.',
	// A preview opens no payment and leaves for nowhere.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { open: SAMPLE.openPayment } }]
};

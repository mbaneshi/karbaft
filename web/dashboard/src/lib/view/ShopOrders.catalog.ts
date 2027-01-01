import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import ShopOrders from './ShopOrders.svelte';

export const entry: CatalogEntry = {
	id: 'shop-orders',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'سفارش‌های فروشگاه',
	summary: "Orders with their queues, search and table.",
	component: ShopOrders,
	definition: 'shop-orders',
	variants: ['orders'],
	slots: [],
	reads: ["--color-text-muted", "--font-size-sm", "--space-gap-inline", "--space-gap-stack"],
	phone: "The buttons wrap and the table scrolls inside the page.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each button, field and row button is in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { list: SAMPLE.listUpTo, waiting: SAMPLE.refreshWaiting } }]
};

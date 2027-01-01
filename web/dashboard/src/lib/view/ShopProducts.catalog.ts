import type { CatalogEntry } from '$lib/components/catalog';
import { SAMPLE } from './pieceSamples';
import ShopProducts from './ShopProducts.svelte';

export const entry: CatalogEntry = {
	id: 'shop-products',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'کارت‌های کالا',
	summary: "Product cards with search and category filter.",
	component: ShopProducts,
	definition: 'shop-products',
	variants: ['products'],
	slots: [],
	reads: ["--color-text-muted", "--font-size-sm", "--size-measure-form", "--space-gap-stack"],
	phone: "One card to a row, the photo first.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Search, category, the new button and each card are in the tab order.",
	// Sample answers in place of the server's: a preview asks nothing and writes nothing.
	fixtures: [{ id: 'sample', label: 'نمونه', props: { info: SAMPLE.shopInfo, list: SAMPLE.listUpTo } }]
};

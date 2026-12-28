import { fireEvent, render, screen as dom } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://x/shop/tree'), params: {} } }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/moduleReads', () => ({ moduleDashboard: vi.fn(), readPage: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), getEntity: vi.fn(), revisions: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as reads from '$lib/api/moduleReads';
import * as mods from '$lib/api/modules';
import { Problem } from '$lib/api/core';
import { KIT_DATA } from '$lib/messages/kit-data';
import { PATTERNS } from '$lib/messages/patterns';
import { readOnlyContext } from '$lib/readOnly';
import { session } from '$lib/session.svelte';
import type { ModuleInfo } from '$lib/types';
import { SHOP } from '../messages';
import { pages } from '../pages';
import Page from './+page.svelte';

/** As `crates/modules/shop/screens/products.json`, which the server serves and checks at boot. */
const SCREEN = {
	screen: 'shop-products',
	root: { id: '', type: 'view', children: [{ id: 'records', type: 'list-detail', props: { idPrefix: 'shop-', layout: 'cards', count: true, zeroWords: { 'data.price_rial': 'shop.ask_price' }, rowPage: 'product', newPage: 'new-product', columns: ['data.photos', 'data.name', 'data.price_rial', 'data.category', 'data.in_stock', 'data.published'] }, bind: { from: 'shop.product_list' } }] }
};
const schema = {
	type: 'object',
	'x-order': ['name', 'category', 'price_rial', 'in_stock', 'published', 'photos'],
	properties: {
		name: { type: 'string' },
		category: { type: 'string', 'x-ref': 'shop_category' },
		price_rial: { type: 'integer', 'x-money': true },
		in_stock: { type: 'boolean', 'x-labels': { true: 'shop.in_stock', false: 'shop.out_of_stock' } },
		published: { type: 'boolean' },
		photos: { type: 'array', items: { $ref: '#/$defs/Photo' } }
	},
	$defs: { Photo: { type: 'object', properties: { image: { type: 'string', 'x-widget': 'image_file' }, alt: { type: 'string' } } } }
};
const ent = (type: string, s: object) => ({ type, label: 'کالا', label_plural: 'کالاها', title_field: 'name', schema: s });
const PRODUCT = {
	id: 'p1',
	version: 1,
	data: { name: 'قاب', category: 'c1', price_rial: 0, in_stock: false, published: true, photos: [{ image: 'm1', alt: 'از روبه‌رو' }] }
};

beforeEach(() => {
	vi.resetAllMocks();
	session.currency = 'IRR';
	session.perms = ['*:*'];
	vi.mocked(mods.modules).mockResolvedValue([
		{ id: 'shop', enabled: true, entities: [ent('shop_product', schema), ent('shop_category', { type: 'object', properties: {} })] } as unknown as ModuleInfo
	]);
	vi.mocked(reads.moduleDashboard).mockResolvedValue({
		screens: [SCREEN],
		reads: [{ name: 'shop.product_list', record: 'shop_product', filters: ['category', 'in_stock', 'published'] }],
		words: { 'shop.in_stock': 'موجود', 'shop.out_of_stock': 'ناموجود', 'shop.ask_price': 'تماس بگیرید' }
	});
	vi.mocked(reads.readPage).mockResolvedValue({ items: [PRODUCT], next: null, count: 1, total: 6 });
	vi.mocked(entities.listEntities).mockImplementation(async (type) => ({
		items: type === 'shop_category' ? [{ id: 'c1', version: 1, data: { name: 'قاب‌ها' } }] : [PRODUCT],
		next: null
	}));
});

describe('the product list drawn from data', () => {
	it('draws a card from the module read: every field as given, by the column kinds', async () => {
		render(Page);
		expect(await dom.findByRole('link', { name: 'قاب' })).toHaveAttribute('href', '/shop/products/p1');
		expect(await dom.findAllByText('قاب‌ها')).not.toHaveLength(0);
		expect(dom.getByRole('img', { name: 'از روبه‌رو' })).toHaveAttribute('src', '/media/m1?w=480');
		expect(dom.getByText('تماس بگیرید')).toBeInTheDocument();
		expect(dom.getByText('ناموجود')).toBeInTheDocument();
		expect(dom.getByText('۱ کالا')).toBeInTheDocument();
		// "New" stands in the page's header, once.
		expect(dom.getAllByRole('button', { name: PATTERNS.create('کالا') })).toHaveLength(1);
		expect(dom.getByRole('button', { name: PATTERNS.create('کالا') }).closest('header')).not.toBeNull();
		expect(reads.readPage).toHaveBeenCalledWith('shop.product_list', expect.objectContaining({ count: true }));
	});

	it('says how many of all show once the list is narrowed', async () => {
		render(Page);
		await dom.findByRole('link', { name: 'قاب' });
		await fireEvent.input(dom.getByRole('searchbox'), { target: { value: 'قاب' } });
		expect(await dom.findByText(KIT_DATA.countOf('۱', '۶', 'کالا'))).toBeInTheDocument();
	});

	it('offers nothing to write on a shop that may only be read', async () => {
		render(Page, { context: readOnlyContext() });
		await dom.findByRole('link', { name: 'قاب' });
		expect(dom.queryByRole('button', { name: PATTERNS.create('کالا') })).toBeNull();
	});

	it('offers beside the search the first two choices of the screen\'s columns, and no more', async () => {
		render(Page);
		await dom.findByRole('link', { name: 'قاب' });
		await vi.waitFor(() => expect(document.getElementById('shop-by-data-category')).not.toBeNull());
		expect([...document.querySelectorAll('[id^="shop-by-"]')].map((e) => e.id)).toEqual(['shop-by-data-category', 'shop-by-data-in_stock']);
	});

	it('shows no id where the referenced row may not be read', async () => {
		vi.mocked(entities.listEntities).mockImplementation(async (type) => {
			if (type === 'shop_category') throw new Problem({ title: '', detail: '', status: 403, code: 'auth.forbidden' });
			return { items: [PRODUCT], next: null };
		});
		vi.mocked(entities.revisions).mockResolvedValue([{ version: 1, at: '2026-12-28T00:00:00Z', actor: 'u', event: 'created', data: PRODUCT.data }]);
		vi.mocked(entities.getEntity).mockResolvedValue(PRODUCT as never);
		render(Page, { context: readOnlyContext() });
		await dom.findByRole('link', { name: 'قاب' });
		await vi.waitFor(() => expect(entities.listEntities).toHaveBeenCalledWith('shop_category', expect.anything()));
		expect(document.body.textContent).not.toContain('c1');
	});

	it('says there is no product yet', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Page);
		expect(await dom.findByText(SHOP.emptyTitle)).toBeInTheDocument();
		expect(reads.readPage).not.toHaveBeenCalled();
	});
});

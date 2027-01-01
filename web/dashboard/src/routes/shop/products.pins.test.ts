// What `/shop` does today, held before its drawing moves: waiting, failed, a locked or a
// read-only shop, the search the server is asked, the category filter and the cap.
import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import { goto } from '$app/navigation';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { readOnlyContext } from '$lib/readOnly';
import { session } from '$lib/session.svelte';
import type { EntityRow, ModuleInfo } from '$lib/types';
import { SHOP } from './messages';
import Products from './+page.svelte';

const row = (id: string, data: Record<string, unknown>): EntityRow => ({ id, version: 1, data, updated_at: '2026-12-07T08:30:00Z' });
const product = (id: string, name: string, category = 'c1') => row(id, { name, category, price_rial: 1250000, in_stock: true, published: true, photos: [] });
const cats = [row('c1', { name: 'قاب گوشی' }), row('c2', { name: 'شارژر' })];
const ent = (type: string) => ({ type, label: type, label_plural: type, title_field: 'name', schema: { type: 'object', properties: {} } });
const shop = { id: 'shop', label: 'فروشگاه', enabled: true, entities: ['shop_category', 'shop_product', 'shop_request'].map(ent) } as unknown as ModuleInfo;

const answer = (products: EntityRow[], next: string | null = null) =>
	vi.mocked(entities.listEntities).mockImplementation(async (type) =>
		type === 'shop_product' ? { items: next ? [product(`p${asked().length}`, 'قاب مشکی')] : products, next, ref_titles: {} } : { items: cats, next: null }
	);
const asked = () => vi.mocked(entities.listEntities).mock.calls.filter(([type]) => type === 'shop_product');

beforeEach(() => {
	vi.mocked(mods.modules).mockReset().mockResolvedValue([shop]);
	vi.mocked(entities.listEntities).mockReset();
	vi.mocked(goto).mockReset();
	session.currency = 'IRR';
});

describe('the products screen, as it is today', () => {
	it('waits under its title, with no way to add and no search', async () => {
		vi.mocked(entities.listEntities).mockReturnValue(new Promise(() => {}));
		render(Products);
		expect(await screen.findByRole('heading', { name: SHOP.products })).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: SHOP.newProduct })).toBeNull();
		expect(screen.queryByRole('search')).toBeNull();
	});

	it('says a failed read and reads again when asked', async () => {
		vi.mocked(entities.listEntities).mockRejectedValue(new TypeError('offline'));
		render(Products);
		const again = within(await screen.findByRole('alert')).getByRole('button');
		expect(screen.queryByRole('search')).toBeNull();
		answer([product('p1', 'قاب مشکی')]);
		await fireEvent.click(again);
		expect(await screen.findByRole('link', { name: 'قاب مشکی' })).toBeInTheDocument();
	});

	it('asks the server for what is typed, once, and clears it with the category', async () => {
		answer([product('p1', 'قاب مشکی')]);
		render(Products);
		const box = await screen.findByRole('searchbox');
		answer([]);
		await fireEvent.input(box, { target: { value: ' شار ' } });
		await fireEvent.submit(screen.getByRole('search'));
		expect(await screen.findByText(SHOP.noMatchTitle)).toBeInTheDocument();
		expect(asked().at(-1)?.[1]?.q).toBe('شار');
		answer([product('p1', 'قاب مشکی')]);
		await fireEvent.click(screen.getByRole('button', { name: SHOP.clearFilters }));
		expect(await screen.findByRole('link', { name: 'قاب مشکی' })).toBeInTheDocument();
		// The form is drawn anew after an empty answer, so the box is looked for again.
		expect(screen.getByRole('searchbox')).toHaveValue('');
		expect(asked().at(-1)?.[1]?.q).toBeUndefined();
	});

	it('narrows to the chosen category without asking again, and counts both', async () => {
		answer([product('p1', 'قاب مشکی'), product('p2', 'شارژر دیواری', 'c2')]);
		render(Products);
		await screen.findByRole('list', { name: SHOP.list });
		const reads = asked().length;
		const press = async (el: HTMLElement) => {
			await fireEvent.pointerDown(el, { button: 0, pointerType: 'mouse', pointerId: 1 });
			await fireEvent.pointerUp(el, { button: 0, pointerType: 'mouse', pointerId: 1 });
		};
		await press(screen.getByRole('combobox', { name: new RegExp(SHOP.category) }));
		const option = await screen.findByRole('option', { name: 'شارژر' });
		await press(option);
		await fireEvent.click(option);
		const list = screen.getByRole('list', { name: SHOP.list });
		expect(within(list).getAllByRole('listitem')).toHaveLength(1);
		expect(screen.getByText('۱ از ۲ کالا')).toBeInTheDocument();
		expect(asked()).toHaveLength(reads);
	});

	it('says when the list stopped at its cap', async () => {
		answer([product('p1', 'قاب مشکی')], 'more');
		render(Products);
		expect(await screen.findByRole('note')).toHaveTextContent(SHOP.capped(String(asked().length).replace(/\d/g, (d) => '۰۱۲۳۴۵۶۷۸۹'[+d])));
	});

	it('goes to a new product by the header’s button', async () => {
		answer([product('p1', 'قاب مشکی')]);
		render(Products);
		await fireEvent.click(await screen.findByRole('button', { name: SHOP.newProduct }));
		expect(goto).toHaveBeenCalledWith('/admin/shop/products/new');
	});

	it('offers nothing to add in a shop that may only be read', async () => {
		answer([]);
		render(Products, { context: readOnlyContext() });
		expect(await screen.findByText(SHOP.emptyTitle)).toBeInTheDocument();
		expect(screen.queryByText(SHOP.emptyText)).toBeNull();
		expect(screen.queryByRole('button')).toBeNull();
	});
});

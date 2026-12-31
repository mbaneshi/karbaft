import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://x/shop'), params: {} } }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), getEntity: vi.fn(), revisions: vi.fn() };
});

import * as auth from '$lib/api/auth';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { GUIDE_UI } from '$lib/messages/guides';
import { MODULES } from '$lib/messages/modules';
import { reachable } from '$lib/reachable';
import { readOnlyContext } from '$lib/readOnly';
import type { ModuleInfo } from '$lib/types';
import Products from './+page.svelte';
import Categories from './categories/+page.svelte';
import Editor from './Editor.svelte';
import { ORDERS, SHOP } from './messages';
import OrderView from './OrderView.svelte';

const ent = (type: string) => ({
	type,
	label: type,
	label_plural: type,
	title_field: 'name',
	schema: { type: 'object', 'x-order': ['name'], properties: { name: { type: 'string', 'x-label': 'نام' } } }
});
const locked = { feature: 'module:shop', unit: 'feature:module:shop', trial_available: false, readable: true };
const shop = { id: 'shop', enabled: false, locked, entities: ['shop_category', 'shop_product', 'shop_order', 'shop_settings'].map(ent) };
const context = readOnlyContext();

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(mods.modules).mockResolvedValue([shop as unknown as ModuleInfo]);
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] });
	vi.mocked(entities.revisions).mockResolvedValue([]);
});

describe('a shop that may only be read', () => {
	it('lists products and offers no new one', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [{ id: 'p1', version: 1, data: { name: 'قاب', photos: [] } }], next: null });
		render(Products, { context });
		await screen.findByText('قاب');
		expect(reachable()).not.toContain(SHOP.newProduct);
	});

	it('opens a category from its list, with nothing to add or edit', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [{ id: 'c1', version: 1, data: { name: 'قاب‌ها' } }], next: null });
		render(Categories, { context });
		expect(await screen.findByRole('button', { name: MODULES.view('قاب‌ها') })).toBeInTheDocument();
		expect(reachable().filter((n) => /تازه|ویرایش|ساخت|افزودن/.test(n))).toEqual([]);
	});

	it('shows one record as text', async () => {
		vi.mocked(entities.getEntity).mockResolvedValue({ id: 'p1', version: 1, data: { name: 'قاب' } });
		render(Editor, { context, props: { type: 'shop_product', id: 'p1', list: '/shop', listLabel: 'کالاها' } });
		await screen.findByText('نام');
		expect(reachable()).toEqual([]);
	});

	it('shows an order with none of its moves', async () => {
		const data = { number: 1, state: 'new', payment_state: 'claimed', payment_method: 'card', name: 'سارا', lines: [], total_rial: 1000 };
		vi.mocked(entities.getEntity).mockResolvedValue({ id: 'o1', version: 1, data });
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(OrderView, { context, props: { id: 'o1' } });
		await screen.findByText('سارا');
		expect(screen.queryByRole('button', { name: ORDERS.confirmPayment })).toBeNull();
		expect(reachable()).toEqual([]);
	});
});

describe('an empty list that may only be read', () => {
	it('invites nobody to make anything and teaches nothing', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Products, { context });
		await screen.findByText(SHOP.emptyTitle);
		expect(screen.queryByText(SHOP.emptyText)).toBeNull();
		expect(screen.queryByRole('region', { name: GUIDE_UI.what })).toBeNull();
		expect(screen.queryByRole('button', { name: GUIDE_UI.what })).toBeNull();
		expect(screen.queryByRole('button', { name: GUIDE_UI.what })).toBeNull();
	});

	it('still explains itself where it may be written', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Products);
		await screen.findByText(SHOP.emptyText);
		await fireEvent.click(await screen.findByRole('button', { name: GUIDE_UI.what }));
		expect(screen.getByRole('region', { name: GUIDE_UI.what })).toBeInTheDocument();
	});
});

import { render, screen as dom, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://x/shop/tree'), params: {} } }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/daftar', async (orig) => {
	const real = await orig<typeof import('$lib/api/daftar')>();
	return { ...real, catalogue: vi.fn(), browse: vi.fn(), getRow: vi.fn(), rowHistory: vi.fn() };
});
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), getEntity: vi.fn() };
});

import * as auth from '$lib/api/auth';
import * as daftar from '$lib/api/daftar';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { reachable } from '$lib/reachable';
import { readOnlyContext } from '$lib/readOnly';
import { PATTERNS } from '$lib/messages/patterns';
import type { ModuleInfo } from '$lib/types';
import { VIEWS } from '$lib/view/registry';
import served from '../../../../e2e/fixtures/views.json';
import { SHOP } from '../messages';
import Page from './+page.svelte';
import doc from './screen.json';
import { COLUMNS } from './source';

const col = (name: string, kind = 'text') => ({
	name,
	label: name,
	sql_type: 'TEXT',
	kind: kind as never,
	nullable: true,
	primary_key: false,
	mask: 'visible' as const,
	sortable: true,
	foreign_key: null
});
const TABLE = {
	name: 'shop_shop_product',
	label: null,
	class: 'entity' as const,
	entity_type: 'shop_product',
	editable: true,
	owner_screen: null,
	rows: 1,
	columns: [col('id'), ...COLUMNS.map((c) => col(c, c === 'data.price_rial' ? 'integer' : c === 'data.in_stock' || c === 'data.published' ? 'boolean' : 'text'))]
};
const value = (v: unknown) => ({ state: 'value' as const, value: v });
const ROW = {
	key: 'p1',
	version: 1,
	cells: { 'data.name': value('قاب'), 'data.category': value('c1'), 'data.price_rial': value(0), 'data.in_stock': value(1), 'data.published': value(0) }
};
const entity = { type: 'shop_product', label: 'کالا', label_plural: 'کالاها', title_field: 'name', schema: { type: 'object', properties: {} } };

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(mods.modules).mockResolvedValue([{ id: 'shop', enabled: true, entities: [entity] } as unknown as ModuleInfo]);
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] });
	vi.mocked(daftar.catalogue).mockResolvedValue({ tables: [TABLE] });
	vi.mocked(daftar.browse).mockResolvedValue({ columns: COLUMNS, rows: [ROW], next: null });
	vi.mocked(entities.listEntities).mockImplementation(async (type) => ({
		items: type === 'shop_category' ? [{ id: 'c1', version: 1, data: { name: 'قاب‌ها' } }] : [{ id: 'p1', version: 1, data: { name: 'قاب' } }],
		next: null
	}));
});

describe('the product list drawn from data', () => {
	it('its document names a registered view, a declared read and a declared filter', () => {
		const [node] = doc.root.children;
		expect(VIEWS[node.type]).toBeTruthy();
		const read = served.reads.find((r) => r.name === node.bind.from)!;
		expect(read).toBeTruthy();
		for (const filter of Object.keys(node.bind.where)) expect(read.filters).toContain(filter);
	});

	it('shows names for categories and words for a price of zero, newest first', async () => {
		render(Page);
		const grid = await dom.findByRole('grid');
		expect(await within(grid).findByText('قاب‌ها')).toBeInTheDocument();
		expect(within(grid).getByText(SHOP.priceCall)).toBeInTheDocument();
		expect(daftar.browse).toHaveBeenCalledWith('shop_shop_product', expect.objectContaining({ sort: 'updated_at', desc: true }));
		expect(reachable()).toContain(SHOP.newProduct);
		// One button makes a product: the frame's, not the table's own.
		expect(dom.queryByRole('button', { name: PATTERNS.create('کالا') })).toBeNull();
	});

	it('offers nothing to write on a shop that may only be read', async () => {
		render(Page, { context: readOnlyContext() });
		await dom.findByRole('grid');
		expect(reachable()).not.toContain(SHOP.newProduct);
	});

	it('says there is no product yet', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Page);
		expect(await dom.findByText(SHOP.emptyTitle)).toBeInTheDocument();
		expect(dom.queryByRole('grid')).toBeNull();
	});
});

import { render, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { readOnlyContext } from '$lib/readOnly';
import { TREE_KEY } from '$lib/screens/switch';
import type { ModuleInfo } from '$lib/types';
import * as later from '$lib/screens/loadTree';
import List from './categories/+page.svelte';
import Category from './categories/[id]/+page.svelte';
import Delivery from './delivery/[id]/+page.svelte';
import Product from './products/[id]/+page.svelte';

// The last part of a drawn record page does not arrive.
vi.mock('./DrawnRecord.svelte', () => {
	throw new Error('the part did not arrive');
});
vi.mock('$app/state', () => ({ page: { params: { id: '1' }, url: new URL('http://localhost/admin') } }));
vi.mock('$lib/api/entities');
vi.mock('$lib/api/modules');
vi.mock('$lib/screens/loadTree', async (real) => ({ loadTree: vi.fn((await real<typeof later>()).loadTree) }));

const TYPES = ['shop_category', 'shop_delivery_method', 'shop_product'];
const shop = { id: 'shop', enabled: true, entities: TYPES.map((type) => ({ type, label_fa: type, schema: { type: 'object', properties: {} } })) } as unknown as ModuleInfo;

beforeEach(() => {
	const load = vi.mocked(later.loadTree).getMockImplementation();
	vi.resetAllMocks();
	vi.mocked(later.loadTree).mockImplementation(load!);
	localStorage.setItem(TREE_KEY, '1');
	vi.mocked(mods.modules).mockResolvedValue([shop]);
	vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
	vi.mocked(entities.getEntity).mockResolvedValue({ id: '1', version: 1, data: {} });
	vi.mocked(entities.revisions).mockResolvedValue([]);
});

describe('a record page whose drawn part does not arrive', () => {
	it.each([
		['category', Category, 'shop_category'],
		['delivery method', Delivery, 'shop_delivery_method'],
		['product', Product, 'shop_product']
	] as const)('%s: today’s page stands in its place and reads the record', async (_, Page, type) => {
		render(Page, { context: new Map([[readOnlyContext, () => false]]) });
		await waitFor(() => expect(entities.getEntity).toHaveBeenCalledWith(type, '1'));
	});
});

describe('a drawn page whose tree is on its way', () => {
	it.each([
		['the list', List],
		['a record', Category]
	] as [string, typeof Category][])('%s shows grey lines, not an empty page', (_, Page) => {
		vi.mocked(later.loadTree).mockImplementation(() => new Promise(() => {}));
		const { container } = render(Page, { context: new Map([[readOnlyContext, () => false]]) });
		expect(container.querySelector('.skeleton')).not.toBeNull();
	});
});

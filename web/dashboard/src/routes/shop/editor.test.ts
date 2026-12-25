import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), createEntity: vi.fn() };
});

import { goto } from '$app/navigation';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { PATTERNS } from '$lib/messages/patterns';
import type { ModuleInfo } from '$lib/types';
import Editor from './Editor.svelte';
import { SHOP } from './messages';

const text = (label: string) => ({ type: 'string', 'x-widget': 'text', 'x-label': label });
const flag = (label: string) => ({ type: 'boolean', 'x-label': label });
const product = {
	type: 'shop_product',
	label: 'کالا',
	label_plural: 'کالاها',
	title_field: 'name',
	schema: {
		type: 'object',
		properties: { name: text('نام کالا'), slug: text('نشانی'), code: text('کد کالا'), category: text('دسته'), published: flag('منتشر شود'), in_stock: flag('موجود است') }
	}
};
const show = () =>
	render(Editor, { props: { type: 'shop_product', id: 'new', list: '/shop', listLabel: 'کالاها' } });

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(mods.modules).mockResolvedValue([{ id: 'shop', enabled: true, entities: [product] } as unknown as ModuleInfo]);
	vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
	vi.mocked(entities.createEntity).mockImplementation(async (type) => ({ id: type === 'shop_category' ? 'c-other' : 'p9', version: 1 }) as never);
});

describe('a new product', () => {
	it('says before saving that a buyer will not see it, and keeps it open after', async () => {
		show();
		expect(await screen.findByText(SHOP.seen.willNo, { exact: false })).toBeInTheDocument();
		await fireEvent.input(screen.getByLabelText('نام کالا', { exact: false }), { target: { value: 'لیوان' } });
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.save }));
		await waitFor(() => expect(goto).toHaveBeenCalledWith(expect.stringContaining('/shop/products/p9')));
	});

	it('needs no category, address or code; one tap shows it', async () => {
		show();
		await screen.findByText(SHOP.seen.willNo, { exact: false });
		await fireEvent.input(screen.getByLabelText('نام کالا', { exact: false }), { target: { value: 'لیوان' } });
		await fireEvent.click(screen.getByRole('button', { name: SHOP.seen.saveShow }));
		await waitFor(() => expect(entities.createEntity).toHaveBeenCalledTimes(2));
		expect(entities.createEntity).toHaveBeenNthCalledWith(1, 'shop_category', { name: SHOP.otherCategory, slug: 'other', position: 0, attributes: [], published: true });
		expect(entities.createEntity).toHaveBeenNthCalledWith(2, 'shop_product', expect.objectContaining({ slug: 'p-1', code: 'K-1', category: 'c-other', published: true }));
	});
});

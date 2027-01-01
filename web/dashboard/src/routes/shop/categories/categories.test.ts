/**
 * `/shop/categories` as an owner meets it, asked twice: today's page and the
 * page drawn from its document. The same answers hold for both.
 */
import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import * as auth from '$lib/api/auth';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { Problem } from '$lib/api';
import { readOnlyContext } from '$lib/readOnly';
import { session } from '$lib/session.svelte';
import { TREE_KEY } from '$lib/screens';
import type { ModuleInfo } from '$lib/types';
import { SHOP } from '../messages';
import Categories from './+page.svelte';
// The site's own schema, so that a word it loses is seen here.
import { ENTITIES } from '$lib/messages/entities';
import SCHEMAS from '../../../../e2e/fixtures/shop.json';
import { warmViews } from '$lib/view/registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', async (original) => ({ ...(await original<object>()), goto }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (original) => ({ ...(await original<object>()), listEntities: vi.fn() }));

const type = (name: string) => ({ type: name, label: name, label_plural: name, title_field: 'name', schema: name === 'shop_category' ? SCHEMAS.shop_category : SCHEMAS.shop_product });
/** Today's page knows the shop by its products' type. */
const shop = (enabled: boolean) => ({ id: 'shop', enabled, entities: ['shop_category', 'shop_product'].map(type) }) as unknown as ModuleInfo;

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

describe.each([
	['today’s page', false],
	['the document’s page', true]
])('/shop/categories, %s', (_, tree) => {
	beforeEach(() => {
		vi.resetAllMocks();
		localStorage.clear();
		if (tree) localStorage.setItem(TREE_KEY, '1');
		session.perms = [];
		vi.mocked(mods.modules).mockResolvedValue([shop(true)]);
		vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] });
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
	});

	it('empty: its own words, both ways to a new category', async () => {
		render(Categories);
expect(await screen.findByText(SHOP.categoriesEmptyTitle)).toBeInTheDocument();
		expect(screen.getByText(SHOP.categoriesEmptyText)).toBeInTheDocument();
		expect(screen.getByRole('button', { name: SHOP.newCategory })).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: SHOP.firstCategory }));
		expect(goto).toHaveBeenCalledWith(expect.stringMatching(/\/shop\/categories\/new$/));
	});

	it('empty and only read: the title of the empty list, nothing to make', async () => {
		render(Categories, { context: readOnlyContext() });
expect(await screen.findByText(SHOP.categoriesEmptyTitle)).toBeInTheDocument();
		expect(screen.queryByText(SHOP.categoriesEmptyText)).toBeNull();
		expect(screen.queryByRole('button', { name: SHOP.newCategory })).toBeNull();
		expect(screen.queryByRole('button', { name: SHOP.firstCategory })).toBeNull();
	});

	it('off: the title, the shop’s sentence, and no button', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop(false)]);
		vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 404, code: 'module.disabled', title: '', detail: '' }));
		render(Categories);
		expect(await screen.findByText(SHOP.off)).toBeInTheDocument();
		expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(SHOP.categories);
		expect(screen.queryByRole('button', { name: SHOP.newCategory })).toBeNull();
		expect(screen.queryByRole('grid')).toBeNull();
	});

	it('writes published or draft as a word', async () => {
		const row = (id: string, name: string, published: boolean) => ({ id, version: 1, data: { name, attributes: [], published }, updated_at: '2026-12-01T00:00:00Z' });
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [row('c1', 'پوشاک', true), row('c2', 'کفش', false)], next: null });
		render(Categories);
		expect((await screen.findByText('پوشاک')).closest('tr')!.textContent).toContain(ENTITIES.published);
		expect(screen.getByText('کفش').closest('tr')!.textContent).toContain(ENTITIES.draft);
	});
});

/**
 * `/shop/categories/[id]` and `/shop/delivery/[id]` as an owner meets them,
 * pinned on today's pages before they are drawn from documents, then run on
 * both ways.
 */
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import * as auth from '$lib/api/auth';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { ENTITIES } from '$lib/messages/entities';
import { PATTERNS } from '$lib/messages/patterns';
import { readOnlyContext } from '$lib/readOnly';
import { TREE_KEY } from '$lib/screens';
import { session } from '$lib/session.svelte';
import type { ModuleInfo } from '$lib/types';
import SCHEMAS from '../../../e2e/fixtures/shop.json';
import CategoryPage from './categories/[id]/+page.svelte';
import MethodPage from './delivery/[id]/+page.svelte';
import ProductPage from './products/[id]/+page.svelte';
import { ORDERS, SHOP } from './messages';
import { warmViews } from '$lib/view/registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const goto = vi.hoisted(() => vi.fn());
const at = vi.hoisted(() => ({ id: 'r1', path: '' }));
vi.mock('$app/navigation', async (original) => ({ ...(await original<object>()), goto }));
vi.mock('$app/state', () => ({
	page: {
		get params() {
			return { id: at.id };
		},
		get url() {
			return new URL(`http://x${at.path}/${at.id}`);
		}
	}
}));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (original) => ({
	...(await original<object>()),
	getEntity: vi.fn(),
	listEntities: vi.fn(),
	createEntity: vi.fn(),
	updateEntity: vi.fn(),
	deleteEntity: vi.fn(),
	revisions: vi.fn()
}));

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const PAGES = [
	{
		type: 'shop_product' as const,
		Page: ProductPage,
		list: '/shop',
		record: '/shop/products',
		listName: SHOP.products,
		label: 'کالا',
		data: { name: 'قاب مشکی', slug: 'case', code: 'K-1', category: 'c1', price_rial: 1250000, in_stock: true, photos: [], description: '', attributes: [], published: false },
		on: 'published',
		badge: true
	},
	{
		type: 'shop_category' as const,
		Page: CategoryPage,
		list: '/shop/categories',
		record: '/shop/categories',
		listName: SHOP.categories,
		label: 'دستهٔ کالا',
		data: { name: 'قاب گوشی', slug: 'cases', position: 0, attributes: [], published: false },
		on: 'published',
		badge: true
	},
	{
		type: 'shop_delivery_method' as const,
		Page: MethodPage,
		list: '/shop/delivery',
		record: '/shop/delivery',
		listName: ORDERS.delivery,
		label: 'روش ارسال',
		data: { name: 'پیک', price_rial: 600000, position: 1, active: false },
		on: 'active',
		badge: false
	}
];

describe.each(PAGES.flatMap((p) => (['today', 'document'] as const).map((way) => ({ ...p, way }))))('$list/[id], $way', (p) => {
	const shop = (enabled: boolean) =>
		({ id: 'shop', enabled, entities: [...new Set(['shop_product', 'shop_category', p.type])].map((type) => ({ type, label: type === p.type ? p.label : 'کالا', label_plural: type, title_field: 'name', schema: SCHEMAS[type as keyof typeof SCHEMAS] })) }) as unknown as ModuleInfo;
	const show = (id = 'r1', context?: Map<unknown, unknown>) => {
		at.id = id;
		return render(p.Page, { context });
	};
	const heading = (name: string) => screen.findByRole('heading', { level: 1, name });
	const nameBox = () => screen.findByRole('textbox', { name: /^نام/ });
	const listHref = () => expect.stringMatching(new RegExp(`${p.list}$`));

	beforeEach(() => {
		vi.resetAllMocks();
		localStorage.clear();
		if (p.way === 'document') localStorage.setItem(TREE_KEY, '1');
		session.perms = [];
		session.currency = 'IRR';
		at.path = `/admin${p.record}`;
		vi.mocked(auth.me).mockImplementation(async () => ({ perms: session.perms }) as never);
		vi.mocked(mods.modules).mockResolvedValue([shop(true)]);
		// The categories a product may stand in; `n9` is the one made for who chose none.
		vi.mocked(entities.listEntities).mockImplementation(async (type) => ({
			items: type === 'shop_category' ? ['c1', 'n9'].map((id) => ({ id, version: 1, data: { name: id, slug: id, published: true } })) : [],
			next: null
		}));
		vi.mocked(entities.getEntity).mockResolvedValue({ id: 'r1', version: 2, data: p.data });
		vi.mocked(entities.revisions).mockResolvedValue([]);
		vi.mocked(entities.createEntity).mockResolvedValue({ id: 'n9', version: 1 } as never);
		vi.mocked(entities.updateEntity).mockResolvedValue({ id: 'r1', version: 3 } as never);
		vi.mocked(entities.deleteEntity).mockResolvedValue(undefined as never);
	});

	it('the record: its name, its kind, the way back, and that a buyer does not see it', async () => {
		const { container } = show();
		await heading(p.data.name);
		expect(screen.getByRole('link', { name: SHOP.back(p.listName) })).toHaveAttribute('href', expect.stringMatching(new RegExp(`${p.list}$`)));
		expect(container.querySelector('h1')!.closest('header')!.textContent).toContain(p.label);
		expect(await screen.findByText(SHOP.seen.no[p.type], { exact: false })).toBeInTheDocument();
		expect(screen.queryByText(ENTITIES.draft) !== null).toBe(p.badge);
	});

	it('one tap shows it to the buyer, and the head says so', async () => {
		show();
		await heading(p.data.name);
		await fireEvent.click(await screen.findByRole('button', { name: SHOP.seen.show }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledWith(p.type, 'r1', expect.objectContaining({ [p.on]: true }), 2));
		expect(await screen.findByText(SHOP.seen.yes[p.type], { exact: false })).toBeInTheDocument();
		expect(screen.queryByText(ENTITIES.published) !== null).toBe(p.badge);
		expect(goto).not.toHaveBeenCalled();
	});

	it('a product in a hidden category says so, and offers to publish the category', async () => {
		if (p.type !== 'shop_product') return;
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [{ id: 'c1', version: 1, data: { name: 'c1', published: false } }] as never, next: null });
		show();
		expect(await screen.findByRole('button', { name: SHOP.seen.showCategory })).toBeInTheDocument();
		expect(screen.getByText(SHOP.seen.category, { exact: false })).toBeInTheDocument();
	});

	it('a sold-out product a buyer sees is marked back in stock in one tap', async () => {
		if (p.type !== 'shop_product') return;
		vi.mocked(entities.getEntity).mockResolvedValue({ id: 'r1', version: 2, data: { ...p.data, published: true, in_stock: false } });
		show();
		await fireEvent.click(await screen.findByRole('button', { name: SHOP.seen.stock }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledWith(p.type, 'r1', expect.objectContaining({ in_stock: true }), 2));
	});

	it('deleting goes back to the list', async () => {
		show();
		await heading(p.data.name);
		await fireEvent.click(await screen.findByRole('button', { name: PATTERNS.delete }));
		await fireEvent.click(await screen.findByRole('button', { name: PATTERNS.confirmYes }));
		await waitFor(() => expect(goto).toHaveBeenCalledWith(listHref()));
	});

	it('a new one: its own title, saved hidden stays open', async () => {
		const { container } = show('new');
		await heading(SHOP.newTitle[p.type]);
		await fireEvent.input(await nameBox(), { target: { value: 'تازه' } });
		expect(within(container).queryByText(p.label, { selector: 'header p' })).toBeNull();
		expect(screen.queryByText(ENTITIES.draft)).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.save }));
		await waitFor(() => expect(goto).toHaveBeenCalledWith(expect.stringMatching(new RegExp(`${p.record}/n9$`))));
		if (p.type === 'shop_category') expect(entities.createEntity).toHaveBeenCalledWith(p.type, expect.objectContaining({ slug: 'c-1' }));
	});

	it('a new one saved shown goes back to the list', async () => {
		show('new');
		await fireEvent.input(await nameBox(), { target: { value: 'تازه' } });
		await fireEvent.click(await screen.findByRole('button', { name: SHOP.seen.saveShow }));
		await waitFor(() => expect(goto).toHaveBeenCalledWith(listHref()));
	});

	it('an empty field has no badge, not a «no»', async () => {
		if (p.way === 'today' || !p.badge) return;
		vi.mocked(entities.getEntity).mockResolvedValue({ id: 'r1', version: 2, data: { ...p.data, published: undefined } });
		show();
		await heading(p.data.name);
		expect(screen.queryByText(ENTITIES.draft)).toBeNull();
		expect(screen.queryByText(ENTITIES.published)).toBeNull();
	});

	it('without the right to write: the buyer’s line, and no button that would save nothing', async () => {
		session.perms = [`${p.type}:read`];
		show();
		expect(await screen.findByText(SHOP.seen.no[p.type], { exact: false })).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: SHOP.seen.show })).toBeNull();
	});

	it('only read: the values as text, no form', async () => {
		show('r1', readOnlyContext());
		await heading(p.data.name);
		// The record itself first, its name as a value under the heading: only then is «no field» said of it.
		await waitFor(() => expect(screen.getAllByText(p.data.name).length).toBeGreaterThan(1));
		expect(screen.queryByRole('textbox')).toBeNull();
		expect(screen.queryByRole('button', { name: PATTERNS.save })).toBeNull();
	});

	it('off: the list’s name and the shop’s sentence', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop(false)]);
		show();
		expect(await screen.findByText(SHOP.off)).toBeInTheDocument();
		expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(p.listName);
		expect(entities.getEntity).not.toHaveBeenCalled();
		expect(entities.listEntities).not.toHaveBeenCalled();
	});

	it('a failed load says so and can be tried again', async () => {
		vi.mocked(entities.getEntity).mockRejectedValueOnce(new Error('x'));
		show();
		await fireEvent.click(await screen.findByRole('button', { name: /دوباره/ }));
		await heading(p.data.name);
	});
});

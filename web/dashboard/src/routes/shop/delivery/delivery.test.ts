/**
 * What `/shop/delivery` does, run twice: on the page as it stands and on its
 * document. Its headings are the page's, by the
 * column labels the document names.
 */
import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<object>()), modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<object>()), listEntities: vi.fn() }));

import { goto } from '$app/navigation';
import { base } from '$app/paths';
import { Problem } from '$lib/api';
import * as auth from '$lib/api/auth';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { session } from '$lib/session.svelte';
import { ORDERS, SHOP } from '../messages';
import SCHEMAS from '../../../../e2e/fixtures/shop.json';
import Delivery from './+page.svelte';
import { warmViews } from '$lib/view/registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const TYPE = 'shop_delivery_method';
const info = (type: string) => ({
	type,
	label: 'روش ارسال',
	label_plural: 'روش‌های ارسال',
	title_field: 'name',
	// The site's own schema, so that a word it loses is seen here.
	schema: type === TYPE ? SCHEMAS.shop_delivery_method : SCHEMAS.shop_product
});
const shop = (on: boolean) =>
	vi.mocked(mods.modules).mockResolvedValue(on ? ([{ id: 'shop', enabled: true, entities: [info('shop_product'), info(TYPE)] }] as never) : []);
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });
const list = (...items: ReturnType<typeof row>[]) => vi.mocked(entities.listEntities).mockResolvedValue({ items, next: null });

beforeAll(() => {
	globalThis.ResizeObserver ??= class {
		observe() {}
		unobserve() {}
		disconnect() {}
	} as unknown as typeof ResizeObserver;
});
beforeEach(() => {
	vi.clearAllMocks();
	session.perms = [`${TYPE}:read`, `${TYPE}:write`];
	session.currency = 'IRR';
	vi.mocked(auth.me).mockResolvedValue({ perms: session.perms } as never);
	shop(true);
	list(row('m1', { name: 'پیک', price_rial: 600000, position: 1, active: true }), row('m2', { name: 'پست', price_rial: 0, position: 2, active: false }));
});
afterEach(() => {
	session.perms = [];
	session.currency = '';
});

const create = () => screen.queryByRole('button', { name: ORDERS.newMethod });

describe.each([
	['the page', false],
	['its document', true]
])('the delivery methods page: %s', (_, tree) => {
	const headings = [ORDERS.colMethod, ORDERS.colPrice, ORDERS.colPosition, ORDERS.colActive];
	beforeEach(() => (tree ? localStorage.setItem('karb.screens.tree', '1') : localStorage.removeItem('karb.screens.tree')));
	afterEach(() => localStorage.removeItem('karb.screens.tree'));

	it('has one title and reads its record type', async () => {
		render(Delivery);
		await screen.findByText('پیک');
		expect(screen.getByRole('heading', { level: 1 }).textContent).toContain(ORDERS.delivery);
		expect(vi.mocked(entities.listEntities).mock.calls[0][0]).toBe(TYPE);
	});

	it('shows its four columns under their headings', async () => {
		render(Delivery);
		await screen.findByText('پیک');
		const heads = screen.getAllByRole('columnheader').map((h) => h.textContent?.trim());
		expect(heads.slice(0, 4)).toEqual(headings);
		expect(heads).toHaveLength(5);
	});

	it('writes the price as money and the switch as a word', async () => {
		render(Delivery);
		const courier = (await screen.findByText('پیک')).closest('tr')!;
		expect(courier.textContent).toContain('۶۰۰٬۰۰۰ ریال');
		expect(within(courier).getByText(ORDERS.active)).toBeTruthy();
		expect(within(screen.getByText('پست').closest('tr')!).getByText(ORDERS.inactive)).toBeTruthy();
	});

	it('opens a method from its row', async () => {
		render(Delivery);
		await fireEvent.click(await screen.findByRole('button', { name: ORDERS.editMethod('پیک') }));
		expect(goto).toHaveBeenCalledWith(`${base}/shop/delivery/m1`);
	});

	it('offers a new method to who may write it', async () => {
		render(Delivery);
		await screen.findByText('پیک');
		await fireEvent.click(create()!);
		expect(goto).toHaveBeenCalledWith(`${base}/shop/delivery/new`);
	});

	it('offers none without the right', async () => {
		session.perms = [`${TYPE}:read`];
		vi.mocked(auth.me).mockResolvedValue({ perms: session.perms } as never);
		render(Delivery);
		await screen.findByText('پیک');
		expect(create()).toBeNull();
	});

	it('with no method says why one is needed and offers the first', async () => {
		list();
		render(Delivery);
		expect(await screen.findByText(ORDERS.methodsEmptyTitle)).toBeTruthy();
		expect(screen.getByText(ORDERS.methodsEmptyText)).toBeTruthy();
		await fireEvent.click(screen.getByRole('button', { name: ORDERS.firstMethod }));
		expect(goto).toHaveBeenCalledWith(`${base}/shop/delivery/new`);
	});

	it('says the shop is off when it is', async () => {
		shop(false);
		list();
		vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 404, code: 'module.disabled', title: 't', detail: 'd' }));
		render(Delivery);
		expect(await screen.findByText(SHOP.off)).toBeTruthy();
		expect(create()).toBeNull();
	});
});

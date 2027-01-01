/**
 * What `/shop/requests` does today, pinned before its document: who asked, for
 * which product, the start of the message, the status and the last change.
 */
import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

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
import { UI } from '$lib/messages/ui';
import { session } from '$lib/session.svelte';
import { SHOP } from '../messages';
import Requests from './+page.svelte';
import { warmViews } from '$lib/view/registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const TYPE = 'shop_request';
const info = (type: string) => ({
	type,
	label: 'درخواست خرید',
	label_plural: 'درخواست‌های خرید',
	title_field: 'name',
	schema: {
		type: 'object',
		'x-order': ['name', 'phone', 'message', 'product', 'page', 'status'],
		properties: {
			name: { type: 'string', 'x-label': 'نام', 'x-widget': 'text' },
			phone: { type: 'string', 'x-label': 'تلفن', 'x-widget': 'text', 'x-type': 'phone' },
			message: { type: 'string', 'x-label': 'پیام', 'x-widget': 'textarea', maxLength: 2000 },
			page: { type: ['string', 'null'], 'x-label': 'صفحه' },
			product: { type: ['string', 'null'], 'x-label': 'کالا', 'x-ref': 'shop_product' },
			status: { type: 'string', 'x-label': 'وضعیت', default: 'new', enum: ['new', 'done'], 'x-labels': ['تازه', 'انجام‌شده'] }
		}
	}
});
const shop = (on: boolean) =>
	vi.mocked(mods.modules).mockResolvedValue(on ? ([{ id: 'shop', enabled: true, entities: [info('shop_product'), info(TYPE)] }] as never) : []);
const long = 'سلام '.repeat(40);
const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });
const list = (...items: ReturnType<typeof row>[]) =>
	vi.mocked(entities.listEntities).mockResolvedValue({ items, next: null, ref_titles: { p1: 'توپ' } });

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
	vi.mocked(auth.me).mockResolvedValue({ perms: session.perms } as never);
	shop(true);
	list(
		row('r1', { name: 'سارا', phone: '09120000000', message: long, product: 'p1', status: 'done' }),
		row('r2', { name: 'رضا', phone: '09130000000', message: '', product: 'gone' })
	);
});

describe.each([
	['the page', false],
	['its document', true]
])('the purchase requests page: %s', (_, tree) => {
	beforeEach(() => (tree ? localStorage.setItem('karb.screens.tree', '1') : localStorage.removeItem('karb.screens.tree')));
	const headings = [SHOP.colWho, SHOP.colProduct, SHOP.colMessage, SHOP.colStatus, SHOP.colChanged];

	it('lists who asked for what, the start of the message and the status; no phone', async () => {
		const { container } = render(Requests);
		await screen.findByText('سارا');
		const heads = screen.getAllByRole('columnheader').map((h) => h.textContent?.trim());
		expect(heads.slice(0, 5)).toEqual(headings);
		expect(screen.getByText('توپ')).toBeTruthy();
		expect(screen.getByText(UI.refRemoved)).toBeTruthy();
		expect(screen.getByText('انجام‌شده')).toBeTruthy();
		expect(screen.getByText('تازه')).toBeTruthy();
		expect(container.textContent).not.toContain('09120000000');
		expect(container.textContent).not.toContain(long.trim());
		expect(container.textContent).toContain('…');
	});

	it('opens a request from its row, and offers no new one', async () => {
		render(Requests);
		await screen.findByText('سارا');
		await fireEvent.click(screen.getByRole('button', { name: SHOP.openRequest('سارا') }));
		expect(goto).toHaveBeenCalledWith(`${base}/shop/requests/r1`);
		expect(screen.queryByRole('button', { name: /تازه|افزودن/ })).toBeNull();
	});

	it('with none says why and offers nothing', async () => {
		list();
		render(Requests);
		const empty = (await screen.findByText(SHOP.requestsEmptyTitle)).parentElement!;
		expect(screen.getByText(SHOP.requestsEmptyText)).toBeTruthy();
		expect(within(empty).queryByRole('button')).toBeNull();
	});

	it('says the shop is off when it is', async () => {
		shop(false);
		vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 404, code: 'module.disabled', title: 't', detail: 'd' }));
		render(Requests);
		expect(await screen.findByText(SHOP.off)).toBeTruthy();
		expect(screen.queryByRole('grid')).toBeNull();
	});
});

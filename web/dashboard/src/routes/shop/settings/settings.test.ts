/**
 * What `/shop/settings` does today, pinned before its document: waiting, the
 * one row's form, no row yet, failed, no right, module off; never deleted.
 */
import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<object>()), modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<object>()), listEntities: vi.fn(), getEntity: vi.fn(), revisions: vi.fn() }));

import { Problem } from '$lib/api';
import * as auth from '$lib/api/auth';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { KIT } from '$lib/messages/kit';
import { session } from '$lib/session.svelte';
import { ORDERS, SHOP } from '../messages';
import { retentionLine } from '../orders';
import Settings from './+page.svelte';

const info = (type: string) => ({
	type,
	label: 'تنظیمات فروشگاه',
	label_plural: 'تنظیمات فروشگاه',
	title_field: 'key',
	schema: { type: 'object', properties: { key: { type: 'string', 'x-hidden': true }, on_delivery: { type: 'boolean', 'x-label': 'پرداخت در محل' } } }
});
const shop = () =>
	vi.mocked(mods.modules).mockResolvedValue([{ id: 'shop', enabled: true, entities: ['shop_product', 'shop_category', 'shop_delivery_method', 'shop_settings'].map(info) }] as never);
const row = { id: 's1', version: 3, data: { key: 'site', on_delivery: true }, updated_at: '2026-12-01T00:00:00Z' };
const refuse = (status: number, code: string) => vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status, code, title: '', detail: '' }));
const title = () => screen.getByRole('heading', { level: 1 }).textContent;

beforeAll(() => {
	globalThis.ResizeObserver ??= class {
		observe() {}
		unobserve() {}
		disconnect() {}
	} as unknown as typeof ResizeObserver;
});
beforeEach(() => {
	vi.resetAllMocks();
	session.perms = ['*:*'];
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] });
	shop();
	vi.mocked(entities.revisions).mockResolvedValue([]);
	vi.mocked(entities.getEntity).mockResolvedValue(row as never);
	vi.mocked(entities.listEntities).mockImplementation(async (type) => ({ items: type === 'shop_settings' ? [row] : [], next: null }));
});

describe('the shop’s payment settings', () => {
	it('waits under its title', () => {
		vi.mocked(entities.listEntities).mockReturnValue(new Promise(() => {}));
		render(Settings);
		expect(title()).toBe(ORDERS.settings);
		expect(screen.queryByRole('checkbox')).toBeNull();
	});

	it('the one row’s form, with what happens to buyers’ details; it is never deleted', async () => {
		const { container } = render(Settings);
		expect(await screen.findByText('پرداخت در محل')).toBeTruthy();
		expect(entities.getEntity).toHaveBeenCalledWith('shop_settings', 's1');
		expect(title()).toBe(ORDERS.settings);
		expect(container.textContent).toContain(retentionLine(row.data));
		expect(screen.queryByRole('button', { name: /حذف/ })).toBeNull();
	});

	it('with no row yet: the empty form, and nothing is read by id', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Settings);
		expect(await screen.findByText('پرداخت در محل')).toBeTruthy();
		expect(entities.getEntity).not.toHaveBeenCalled();
	});

	it('failed: says why and reads again', async () => {
		vi.mocked(entities.listEntities).mockRejectedValueOnce(new TypeError('offline'));
		render(Settings);
		await fireEvent.click(await screen.findByRole('button', { name: KIT.retry }));
		expect(await screen.findByText('پرداخت در محل')).toBeTruthy();
	});

	it('no right: the «no access» page, with no «again»', async () => {
		refuse(403, 'auth.forbidden');
		render(Settings);
		expect(await screen.findByText(ORDERS.noAccess)).toBeTruthy();
		expect(title()).toBe(ORDERS.settings);
		expect(screen.queryByRole('button', { name: KIT.retry })).toBeNull();
	});

	it('with no row yet, the page keeps its own title, not that of a new record', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Settings);
		expect(await screen.findByText('پرداخت در محل')).toBeTruthy();
		expect(title()).toBe(ORDERS.settings);
	});

	it('module off: says the shop is off', async () => {
		refuse(404, 'module.disabled');
		render(Settings);
		expect(await screen.findByText(SHOP.off)).toBeTruthy();
		expect(screen.queryByRole('checkbox')).toBeNull();
	});
});

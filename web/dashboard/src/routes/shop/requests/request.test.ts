/**
 * `/shop/requests/[id]` as an owner meets it today, pinned before it is drawn
 * from a document: these stay as written and run twice, on the page as it
 * stands and on its document.
 */
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, beforeAll, describe, expect, it, vi } from 'vitest';
import * as auth from '$lib/api/auth';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { ENTITIES } from '$lib/messages/entities';
import { PATTERNS } from '$lib/messages/patterns';
import { readOnlyContext } from '$lib/readOnly';
import { session } from '$lib/session.svelte';
import type { ModuleInfo } from '$lib/types';
import SCHEMAS from '../../../../e2e/fixtures/shop.json';
import { TREE_KEY } from '$lib/screens';
import Page from './[id]/+page.svelte';
import { SHOP } from '../messages';
import { warmViews } from '$lib/view/registry';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', async (original) => ({ ...(await original<object>()), goto }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$app/state', () => ({ page: { params: { id: 'r1' }, url: new URL('http://x/admin/shop/requests/r1') } }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/entities', async (original) => ({
	...(await original<object>()),
	getEntity: vi.fn(),
	listEntities: vi.fn(),
	updateEntity: vi.fn(),
	deleteEntity: vi.fn(),
	revisions: vi.fn()
}));

const type = (name: 'shop_request' | 'shop_product') => ({ type: name, label: name === 'shop_request' ? 'درخواست خرید' : 'کالا', label_plural: name, title_field: 'name', schema: SCHEMAS[name] });
const shop = (enabled: boolean) => ({ id: 'shop', enabled, entities: [type('shop_request'), type('shop_product')] }) as unknown as ModuleInfo;
const data = { name: 'خریدار نمونه', phone: '09120000000', message: 'سلام', product: null, page: null, status: 'new' };
const older = { ...data, status: 'contacted' };

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const show = (context?: Map<unknown, unknown>) =>
	render(Page, { context });
const title = () => screen.findByRole('heading', { level: 1, name: data.name });

beforeEach(() => {
	localStorage.removeItem(TREE_KEY);
	vi.resetAllMocks();
	session.perms = [];
	vi.mocked(auth.me).mockImplementation(async () => ({ perms: session.perms }) as never);
	vi.mocked(mods.modules).mockResolvedValue([shop(true)]);
	vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
	vi.mocked(entities.getEntity).mockResolvedValue({ id: 'r1', version: 2, data });
	vi.mocked(entities.revisions).mockResolvedValue([
		{ version: 1, at: '2026-12-07T08:30:00Z', actor: 'u', event: 'created', data: older }
	] as never);
	vi.mocked(entities.updateEntity).mockResolvedValue({ id: 'r1', version: 3 } as never);
});

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

describe.each(['today', 'document'])('/shop/requests/[id], %s', (way) => {
	beforeEach(() => {
		if (way === 'document') localStorage.setItem(TREE_KEY, '1');
	});

	it('is titled by the sender, says what it is, and leads back to the list', async () => {
		show();
		await title();
		expect(screen.getByText('درخواست خرید')).toBeInTheDocument();
		expect(screen.getByRole('link', { name: SHOP.back(SHOP.requests) })).toHaveAttribute('href', '/admin/shop/requests');
		expect(screen.getByLabelText('تلفن', { exact: false })).toHaveValue(data.phone);
	});

	it('saves the form against the version it read, and stays', async () => {
		show();
		await title();
		await fireEvent.input(screen.getByLabelText('پیام', { exact: false }), { target: { value: 'سلام دوباره' } });
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.save }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledWith('shop_request', 'r1', expect.objectContaining({ message: 'سلام دوباره' }), 2));
		expect(goto).not.toHaveBeenCalled();
	});

	it('deletes only after its question, then goes back to the list', async () => {
		vi.mocked(entities.deleteEntity).mockResolvedValue(undefined as never);
		show();
		await title();
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.delete }));
		expect(entities.deleteEntity).not.toHaveBeenCalled();
		await fireEvent.click(await screen.findByRole('button', { name: PATTERNS.confirmYes }));
		await waitFor(() => expect(entities.deleteEntity).toHaveBeenCalledWith('shop_request', 'r1', 2));
		await waitFor(() => expect(goto).toHaveBeenCalledWith('/admin/shop/requests'));
	});

	it('restores an old version into the form, unsaved', async () => {
		show();
		await title();
		const history = await screen.findByRole('region', { name: ENTITIES.history });
		await fireEvent.click(within(history).getByRole('button', { name: ENTITIES.restore }));
		expect(await screen.findByText(ENTITIES.restoredNotice)).toBeInTheDocument();
		expect(entities.updateEntity).not.toHaveBeenCalled();
	});

	it('offers no saving, deleting or history without the right to write', async () => {
		session.perms = ['shop_request:read'];
		show();
		await title();
		// The record itself first, its phone as a value or in its field: only then is «no button» said of it.
		await waitFor(() => expect(screen.queryByText(data.phone) ?? screen.queryByDisplayValue(data.phone)).not.toBeNull());
		expect(screen.queryByRole('button', { name: PATTERNS.save })).toBeNull();
		expect(screen.queryByRole('button', { name: PATTERNS.delete })).toBeNull();
		expect(screen.queryByRole('region', { name: ENTITIES.history })).toBeNull();
	});

	it('only read: the values as text, no form and no history asked', async () => {
		show(readOnlyContext());
		await title();
		expect(screen.getByText(data.phone)).toBeInTheDocument();
		expect(screen.queryByRole('textbox')).toBeNull();
		expect(screen.queryByRole('button')).toBeNull();
		expect(entities.revisions).not.toHaveBeenCalled();
	});

	it('off: the list’s name and the shop’s sentence, and nothing is asked', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop(false)]);
		show();
		expect(await screen.findByText(SHOP.off)).toBeInTheDocument();
		expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(SHOP.requests);
		expect(entities.getEntity).not.toHaveBeenCalled();
	});

	it('a failed load says so and can be tried again', async () => {
		vi.mocked(entities.getEntity).mockRejectedValueOnce(new Error('x'));
		show();
		await fireEvent.click(await screen.findByRole('button', { name: /دوباره/ }));
		await title();
	});
});

/** A table narrowed by one closed field: the route's `by`, the choice in the address. */
import { render, screen } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ViewNode } from '$lib/api/views';

const state = vi.hoisted(() => ({ url: new URL('http://x/admin/shop/requests') }));
vi.mock('$app/state', () => ({ page: state }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<object>()), modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<object>()), listEntities: vi.fn() }));

import * as auth from '$lib/api/auth';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { ENTITIES } from '$lib/messages/entities';
import { KIT } from '$lib/messages/kit';
import { apiReads } from './apiReads';
import ViewTree from './ViewTree.svelte';
import { warmViews } from './registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const properties = { name: { type: 'string', 'x-label': 'نام' }, status: { type: 'string', enum: ['new', 'done'], default: 'new', 'x-labels': ['تازه', 'انجام شد'], 'x-label': 'وضعیت' } };
const type = { type: 'apples', label: 'سیب', label_plural: 'سیب‌ها', title_field: 'name', schema: { type: 'object', properties } };
const draw = (filter = 'status') => {
	const table: ViewNode = { id: 't', type: 'data-table', props: { label: 'سیب‌ها', emptyTitle: 'هنوز سیبی نیست', filter }, bind: { from: 'entities.list', where: { type: 'apples' } } };
	render(ViewTree, { props: { root: { id: '', type: 'view', children: [table] }, reads: apiReads() } });
};

beforeAll(() => {
	globalThis.ResizeObserver ??= class {
		observe() {}
		unobserve() {}
		disconnect() {}
	} as unknown as typeof ResizeObserver;
});

beforeEach(() => {
	vi.resetAllMocks();
	state.url = new URL('http://x/admin/shop/requests');
	vi.mocked(auth.me).mockResolvedValue({ perms: ['*:*'] } as never);
	vi.mocked(mods.modules).mockResolvedValue([{ id: 'x', enabled: true, entities: [type] }] as never);
	vi.mocked(entities.listEntities).mockImplementation(async (_t, o) => ({
		items: o?.by ? [] : [{ id: 'a', version: 1, data: { name: 'سیب سرخ' }, updated_at: '2026-12-01T00:00:00Z' }],
		next: null
	}));
});

describe('a table’s filter', () => {
	it('starts at «all»; a row without the field reads as the schema’s default', async () => {
		draw();
		await screen.findByText('سیب سرخ');
		expect(screen.getByText(KIT.allChoices)).toBeTruthy();
		expect(screen.getByRole('gridcell', { name: /تازه/ })).toBeTruthy();
		expect(entities.listEntities).toHaveBeenLastCalledWith('apples', expect.not.objectContaining({ by: 'status' }));
	});

	it('takes the choice from the address, and nothing with it is not «nothing yet»', async () => {
		state.url = new URL('http://x/admin/shop/requests?status=done');
		draw();
		await screen.findByText(KIT.noneOfChoice);
		expect(screen.getByRole('button', { name: ENTITIES.showAll })).toBeTruthy();
		expect(screen.queryByText('هنوز سیبی نیست')).toBeNull();
		expect(entities.listEntities).toHaveBeenLastCalledWith('apples', expect.objectContaining({ by: 'status', is: ['done'] }));
	});

	it('passes over a word in the address that the field has not', async () => {
		state.url = new URL('http://x/admin/shop/requests?status=nonsense');
		draw();
		await screen.findByText('سیب سرخ');
	});

	it('on a field that cannot filter says so', async () => {
		draw('name');
		expect(await screen.findByText(KIT.cannotFilter('name'))).toBeTruthy();
	});
});

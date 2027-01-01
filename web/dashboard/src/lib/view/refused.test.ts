/** A part the person has no right to is not drawn: the screen says so once, by the 403 itself. */
import { render, screen } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ViewNode } from '$lib/api/views';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<object>()), modules: vi.fn() }));
vi.mock('$lib/api/daftar', async (orig) => ({ ...(await orig<object>()), catalogue: vi.fn(), browse: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<object>()), listEntities: vi.fn() }));

import { Problem } from '$lib/api';
import * as auth from '$lib/api/auth';
import * as daftar from '$lib/api/daftar';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { KIT } from '$lib/messages/kit';
import { apiReads } from './apiReads';
import ViewTree from './ViewTree.svelte';
import { warmViews } from './registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const type = (name: string) => ({ type: name, label: name, label_plural: name, title_field: 'name', schema: { type: 'object', properties: { name: { type: 'string', 'x-label': 'نام' } } } });
const table = (id: string): ViewNode => ({ id, type: 'data-table', props: { label: id }, bind: { from: 'entities.list', where: { type: id } } });
const root: ViewNode = {
	id: '',
	type: 'view',
	children: [{ id: 'head', type: 'view-head', props: { title: 'دو فهرست', description: 'هر دو.' }, children: [{ id: 'new', type: 'view-action', props: { label: 'تازه', href: '/x/new' } }] }, table('apples'), table('pears')]
};

beforeAll(() => {
	globalThis.ResizeObserver ??= class {
		observe() {}
		unobserve() {}
		disconnect() {}
	} as unknown as typeof ResizeObserver;
});

/** What the routes answer a person who holds `rights`, with the connection sound or cut. */
function as(rights: string[], cut: boolean) {
	vi.mocked(entities.listEntities).mockImplementation(async (t: string) => {
		if (cut) throw new TypeError('offline');
		if (!rights.includes(t)) throw new Problem({ status: 403, code: 'auth.forbidden', title: '', detail: '' });
		return { items: [{ id: t, version: 1, data: { name: `یک ${t}` }, updated_at: '2026-12-01T00:00:00Z' }], next: null };
	});
	render(ViewTree, { props: { root, reads: apiReads() } });
}

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(auth.me).mockResolvedValue({ perms: ['*:*'] } as never);
	vi.mocked(mods.modules).mockResolvedValue([{ id: 'x', enabled: true, entities: [type('apples'), type('pears')] }] as never);
});

const line = () => screen.queryByText(KIT.partsHidden);

describe('a refused part', () => {
	it('both rights: both lists, no line', async () => {
		as(['apples', 'pears'], false);
		await screen.findByText('یک apples');
		await screen.findByText('یک pears');
		expect(line()).toBeNull();
	});

	it.each([
		['apples', 'pears'],
		['pears', 'apples']
	])('only %s: its list, one line, nothing of %s', async (has, lacks) => {
		as([has], false);
		await screen.findByText(`یک ${has}`);
		await screen.findByText(KIT.partsHidden);
		expect(screen.getAllByRole('grid')).toHaveLength(1);
		expect(screen.queryByRole('alert')).toBeNull();
		expect(document.body.textContent).not.toContain(lacks);
	});

	it('neither: the «no access» page, the title and no action', async () => {
		as([], false);
		await screen.findByText(KIT.noAccess);
		expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('دو فهرست');
		expect(screen.queryByText('هر دو.')).toBeNull();
		expect(screen.queryByRole('button', { name: 'تازه' })).toBeNull();
		expect(screen.queryByRole('grid')).toBeNull();
		expect(line()).toBeNull();
	});

	it.each([[['apples', 'pears']], [['apples']], [['pears']], [[] as string[]]])('cut, with rights %j: an error with «again» in each place, never «no right»', async (rights) => {
		as(rights, true);
		await vi.waitFor(() => expect(screen.getAllByRole('button', { name: KIT.retry })).toHaveLength(2));
		expect(line()).toBeNull();
		expect(screen.queryByText(KIT.noAccess)).toBeNull();
	});

	it('neither: the tabs to the neighbouring screens stay', async () => {
		vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 403, code: 'auth.forbidden', title: '', detail: '' }));
		const tabs: ViewNode = { id: 'tabs', type: 'view-tabs', props: { label: 'بخش‌ها', current: '/a', links: [{ to: '/a', label: 'یکم' }, { to: '/b', label: 'دوم' }] } };
		render(ViewTree, { props: { root: { ...root, children: [root.children![0], tabs, table('apples')] }, reads: apiReads() } });
		await screen.findByText(KIT.noAccess);
		expect(screen.getByRole('link', { name: 'دوم' })).toBeTruthy();
		expect(screen.getByRole('heading', { level: 1 })).toBeTruthy();
	});

	it('a 403 with another code is not «no right»: the part is off for this site', async () => {
		vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 403, code: 'data.forbidden', title: '', detail: '' }));
		render(ViewTree, { props: { root, reads: apiReads() } });
		await vi.waitFor(() => expect(entities.listEntities).toHaveBeenCalled());
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.queryByText(KIT.noAccess)).toBeNull();
		expect(line()).toBeNull();
	});

	it('a data table this person may not read: the list of tables lacks it, its own address says «no right»', async () => {
		vi.mocked(daftar.catalogue).mockResolvedValue({ tables: [] } as never);
		vi.mocked(daftar.browse).mockRejectedValue(new Problem({ status: 403, code: 'auth.forbidden', title: '', detail: '' }));
		const one: ViewNode = { id: 't', type: 'data-table', props: { label: 'x' }, bind: { from: 'daftar.browse', where: { table: 'leads' } } };
		render(ViewTree, { props: { root: { id: '', type: 'view', children: [one] }, reads: apiReads() } });
		await screen.findByText(KIT.noAccess);
		expect(daftar.browse).toHaveBeenCalledWith('leads', { limit: 1 });
	});

	it('a screen that says its refusals itself keeps each in its own place', async () => {
		vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 403, code: 'auth.forbidden', title: '', detail: '' }));
		render(ViewTree, { props: { root, reads: apiReads(), refusals: 'in-place' } });
		await vi.waitFor(() => expect(screen.getAllByRole('alert')).toHaveLength(2));
		expect(screen.queryByText(KIT.noAccess)).toBeNull();
		expect(line()).toBeNull();
	});
});

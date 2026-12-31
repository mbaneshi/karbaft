/** The search field of a screen document's table: the read's own `q`, and nothing in the address. */
import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ViewNode } from '$lib/api/views';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<object>()), modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<object>()), listEntities: vi.fn() }));

import { goto } from '$app/navigation';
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

const type = { type: 'apples', label: 'سیب', label_plural: 'سیب‌ها', title_field: 'name', schema: { type: 'object', properties: { name: { type: 'string', 'x-label': 'نام' } } } };
const draw = (where: Record<string, unknown> = {}, props: Record<string, unknown> = { search: true }) => {
	const table: ViewNode = { id: 't', type: 'data-table', props: { label: 'سیب‌ها', emptyTitle: 'هنوز سیبی نیست', ...props }, bind: { from: 'entities.list', where: { type: 'apples', ...where } } };
	render(ViewTree, { props: { root: { id: '', type: 'view', children: [table] }, reads: apiReads() } });
};
const field = () => screen.getByRole('searchbox', { name: ENTITIES.search });

beforeAll(() => {
	globalThis.ResizeObserver ??= class {
		observe() {}
		unobserve() {}
		disconnect() {}
	} as unknown as typeof ResizeObserver;
});

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(auth.me).mockResolvedValue({ perms: ['*:*'] } as never);
	vi.mocked(mods.modules).mockResolvedValue([{ id: 'x', enabled: true, entities: [type] }] as never);
	vi.mocked(entities.listEntities).mockImplementation(async (_t, o) => ({
		items: o?.q ? [] : [{ id: 'a', version: 1, data: { name: 'سیب سرخ' }, updated_at: '2026-12-01T00:00:00Z' }],
		next: null
	}));
});

describe('a table’s search', () => {
	it('sends what is typed, says «nothing found» and not «nothing yet», and clears', async () => {
		const address = location.href;
		draw();
		await screen.findByText('سیب سرخ');
		expect(screen.getByText(KIT.searchNames)).toBeTruthy();
		await fireEvent.input(field(), { target: { value: ' گلابی ' } });
		await fireEvent.submit(screen.getByRole('search'));
		await screen.findByText(ENTITIES.noMatch('گلابی'));
		expect(screen.queryByText('هنوز سیبی نیست')).toBeNull();
		expect(entities.listEntities).toHaveBeenLastCalledWith('apples', expect.objectContaining({ q: 'گلابی' }));
		expect(location.href).toBe(address);
		expect(goto).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByRole('button', { name: ENTITIES.clearSearch }));
		await screen.findByText('سیب سرخ');
		expect(field()).toHaveValue('');
	});

	it('is not drawn unless the document asks', async () => {
		draw({}, {});
		await screen.findByText('سیب سرخ');
		expect(screen.queryByRole('searchbox')).toBeNull();
	});

	it('beside a fixed search of the document is said to be wrong', async () => {
		draw({ q: 'سرخ' });
		expect(await screen.findByText(KIT.searchAndQ)).toBeTruthy();
		expect(screen.queryByRole('searchbox')).toBeNull();
	});
});

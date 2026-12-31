import { render, screen, waitFor } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/state', async () => await import('$lib/testing/page.svelte'));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn().mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] }) }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn().mockResolvedValue([]) }));
vi.mock('$lib/api/daftar', async (orig) => ({ ...(await orig<object>()), catalogue: vi.fn(), browse: vi.fn() }));

import * as daftar from '$lib/api/daftar';
import { TREE_KEY } from '$lib/screens';
import { page } from '$lib/testing/page.svelte';
import TablePage from './t/[table]/+page.svelte';
import { warmViews } from '$lib/view/registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const table = (name: string): daftar.Table => ({
	name,
	label: name,
	class: 'infrastructure',
	entity_type: null,
	editable: false,
	owner_screen: null,
	rows: 0,
	columns: [{ name: 'id', label: null, sql_type: 'TEXT', kind: 'text', nullable: true, primary_key: true, mask: 'visible', sortable: true, foreign_key: null }]
});

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

describe.each(['today', 'document'])('from one daybook table to another, %s', (way) => {
	beforeEach(() => {
		vi.clearAllMocks();
		localStorage.clear();
		if (way === 'document') localStorage.setItem(TREE_KEY, '1');
		page.params = { table: 'first' };
		vi.mocked(daftar.catalogue).mockResolvedValue({ tables: [table('first'), table('second')] });
		vi.mocked(daftar.browse).mockResolvedValue({ columns: ['id'], rows: [], next: null });
	});

	const asked = () => vi.mocked(daftar.browse).mock.calls.map(([q]) => JSON.stringify(q));
	const times = (name: string) => asked().filter((q) => q.includes(`"${name}"`)).length;

	it('asks each table’s rows once', async () => {
		render(TablePage);
		await waitFor(() => expect(times('first')).toBe(1));
		await screen.findByRole('heading', { level: 1, name: 'first' });
		page.params = { table: 'second' };
		await screen.findByRole('heading', { level: 1, name: 'second' });
		await waitFor(() => expect(times('second')).toBe(1));
		await new Promise((r) => setTimeout(r, 50));
		expect([times('first'), times('second')]).toEqual([1, 1]);
	});
});

import { render, screen, waitFor } from '@testing-library/svelte';
import { createRawSnippet, tick } from 'svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/state', async () => await import('$lib/testing/page.svelte'));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn(async () => ({ sub: 'u', username: 'admin', perms: ['*:*'] })), logout: vi.fn() }));
vi.mock('$lib/api/settings', () => ({ schema: vi.fn(async () => ({ groups: [] })) }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn(async () => []) }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn(async () => ({ site_name: 'نمونه', operator_name: 'x', currency: 'IRR' })), version: vi.fn(async () => ({ version: '1', build: 'x' })) }));
import { page } from '$lib/testing/page.svelte';
import Layout from '../../../routes/+layout.svelte';

/** The root layout draws every page, so this holds for the pages of today and the ones to come. */
describe('a page of its own for each address', () => {
	let begun = 0;
	let ended = 0;
	const children = createRawSnippet(() => ({ render: () => '<p>page</p>', setup: () => (begun++, () => void ended++) }));
	const go = async (path: string, params: Record<string, string>) => {
		page.url = new URL(`http://x/admin${path}`);
		page.params = params;
		await tick();
	};
	beforeEach(async () => {
		[begun, ended] = [0, 0];
		await go('/e/note/a', { type: 'note', id: 'a' });
		render(Layout, { children });
		await screen.findByText('page');
		await waitFor(() => expect(begun).toBe(1));
	});

	it('begins anew for another record, and the one before is ended', async () => {
		await go('/e/note/b', { type: 'note', id: 'b' });
		expect([begun, ended]).toEqual([2, 1]);
	});

	it('stays for a filter, a page of a list or a search: only the query changes', async () => {
		await go('/e/note/a?q=x', { type: 'note', id: 'a' });
		await go('/e/note/a?q=x&page=2', { type: 'note', id: 'a' });
		expect([begun, ended]).toEqual([1, 0]);
	});
});

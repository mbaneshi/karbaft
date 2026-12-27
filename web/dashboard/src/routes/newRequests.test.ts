import { render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/mayRequestSite', () => ({ mayRequestSite: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn() }));

import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import * as may from '$lib/mayRequestSite';
import type { ModuleInfo } from '$lib/types';
import NewRequests from './NewRequests.svelte';
import SAMPLE from '../../e2e/fixtures/screens/requests.json';

/** The server's row (`dashboard_shapes` holds it to that), with a name and state of its own. */
const base = SAMPLE['GET /v1/entities/lead'].items[0];
const row = (id: string, status: string) => ({ ...base, id, updated_at: undefined, data: { ...base.data, name: `نام ${id}`, status } });
const leads = (enabled: boolean) => [{ id: 'leads', enabled, entities: [] }] as unknown as ModuleInfo[];

beforeEach(() => {
	vi.mocked(mods.modules).mockReset().mockResolvedValue(leads(true));
	vi.mocked(entities.listEntities).mockReset().mockResolvedValue({ items: [], next: null });
});

describe('new requests on the home screen', () => {
	it('counts and links the requests nobody handled', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [row('a', 'new'), row('b', 'contacted'), row('c', 'new')], next: null });
		render(NewRequests);
		const heading = await screen.findByRole('heading', { level: 2 });
		expect(heading.textContent).toContain('۲');
		expect(screen.getByRole('link', { name: 'نام a' }).getAttribute('href')).toContain('/e/lead/a');
		expect(screen.queryByRole('link', { name: 'نام b' })).toBeNull();
	});

	it('dials the phone in one tap, on a link apart from the name', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [row('a', 'new')], next: null });
		render(NewRequests);
		const call = await screen.findByRole('link', { name: '09120000000' });
		expect(call.getAttribute('href')).toBe('tel:09120000000');
		expect(screen.getByRole('link', { name: 'نام a' }).contains(call)).toBe(false);
	});

	it('shows nothing with no new request, or with requests off', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [row('b', 'contacted')], next: null });
		const { unmount } = render(NewRequests);
		await vi.waitFor(() => expect(entities.listEntities).toHaveBeenCalled());
		expect(screen.queryByRole('heading')).toBeNull();
		unmount();
		vi.mocked(entities.listEntities).mockClear();
		vi.mocked(mods.modules).mockResolvedValue(leads(false));
		render(NewRequests);
		await vi.waitFor(() => expect(mods.modules).toHaveBeenCalled());
		expect(entities.listEntities).not.toHaveBeenCalled();
	});

	it('offers a site request from a message only where asked and allowed', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [row('a', 'new')], next: null });
		vi.mocked(may.mayRequestSite).mockResolvedValue(true);
		const plain = render(NewRequests);
		await screen.findByRole('link', { name: 'نام a' });
		expect(may.mayRequestSite).not.toHaveBeenCalled();
		plain.unmount();
		render(NewRequests, { props: { demo: true } });
		const link = await screen.findByRole('link', { name: 'ساخت دمو برای نام a' });
		expect(link.getAttribute('href')).toContain('/fleet/requests?lead=a');
	});
});

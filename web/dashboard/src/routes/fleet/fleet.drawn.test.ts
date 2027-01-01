/**
 * The sites page drawn from its document: the module off, no right and an empty room.
 */
import { render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { Problem } from '$lib/api';
import * as api from '$lib/api/fleet';
import { modules } from '$lib/api/modules';
import { FLEET } from '$lib/messages/fleet';
import { fill, SCREENS } from '$lib/screens';
import { apiReads } from '$lib/view/apiReads';
import ViewTree from '$lib/view/ViewTree.svelte';
import { WORDS } from './words';

vi.mock('$lib/api/fleet', async (orig) => ({ ...(await orig<typeof import('$lib/api/fleet')>()), fleetStatus: vi.fn(), listSiteRequests: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn(), createEntity: vi.fn() }));

const refused = (status: number, code: string) => new Problem({ status, title: code, detail: code, code });
const fleet = (enabled: boolean) => vi.mocked(modules).mockResolvedValue([{ id: 'fleet', enabled }] as Awaited<ReturnType<typeof modules>>);
const draw = () => render(ViewTree, { props: { root: fill(SCREENS['fleet-sites']), reads: apiReads() } });

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(api.listSiteRequests).mockResolvedValue({ items: [] } as never);
});

describe('the sites page, drawn', () => {
	it('with the module off says so, and shows no error', async () => {
		vi.mocked(api.fleetStatus).mockRejectedValue(refused(404, 'not_found'));
		fleet(false);
		draw();
		expect(await screen.findByTestId('module-off')).toHaveTextContent(WORDS.moduleOff);
		expect(screen.getByRole('heading', { name: FLEET.title })).toBeInTheDocument();
		expect(screen.getAllByRole('alert')).toHaveLength(1);
	});

	it.each([
		['no right', 403, 'auth.forbidden'],
		['a missing address while the module is on', 404, 'not_found']
	])('with %s shows the error and no word about the module', async (_, status, code) => {
		vi.mocked(api.fleetStatus).mockRejectedValue(refused(status, code));
		fleet(true);
		draw();
		expect(await screen.findByRole('alert')).toBeInTheDocument();
		expect(screen.queryByTestId('module-off')).toBeNull();
	});

	it('with no host says nothing of the module', async () => {
		vi.mocked(api.fleetStatus).mockResolvedValue({ stale_after_secs: 900, zone: null, hosts: [] });
		draw();
		await vi.waitFor(() => expect(document.querySelector('[aria-busy=true]')).toBeNull());
		expect(screen.queryByTestId('module-off')).toBeNull();
		expect(screen.queryByRole('alert')).toBeNull();
	});
});

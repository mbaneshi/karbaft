import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, expect, it, vi } from 'vitest';

vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn(async () => ({ country: 'IR' })) }));
const load = vi.hoisted(() => ({ world: vi.fn(), inside: vi.fn(), reload: vi.fn() }));
vi.mock('./insideMaps', async (original) => {
	const real = await original<typeof import('./insideMaps')>();
	return { ...real, world: load.world, INSIDE: { IR: { ...real.INSIDE.IR, load: load.inside } }, reload: load.reload };
});

import { NETWORK_ERROR } from '$lib/api';
import { BAZDID } from '$lib/messages/bazdid';
import ViewMap from './ViewMap.svelte';

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const maps = { world: () => import('$lib/components/data/WorldMap.svelte'), inside: () => import('$lib/components/data/IranMap.svelte') };
const gone = () => Promise.reject(new TypeError('Failed to fetch dynamically imported module'));
const draw = () => render(ViewMap, { title: 'نقشه', measure: 'بازدید', data: [{ key: 'DE', value: 3 }], inside: [{ key: 'IR-23', value: 2 }] });
const again = async () => fireEvent.click(within(await screen.findByRole('alert')).getByRole('button'));

beforeEach(() => {
	vi.clearAllMocks();
	load.world.mockImplementation(maps.world);
	load.inside.mockImplementation(maps.inside);
});

it("a map's file that does not arrive: it says so, and trying again draws the map", async () => {
	load.world.mockImplementationOnce(gone);
	const { container } = draw();
	expect(await screen.findByRole('alert')).toHaveTextContent(NETWORK_ERROR);
	await again();
	await waitFor(() => expect(container.querySelector('path[data-code="DE"]')).not.toBeNull());
	expect(screen.queryByRole('alert')).toBeNull();
	expect(load.reload).not.toHaveBeenCalled();
});

it('the same for the map of the country, and the other tab stands', async () => {
	load.inside.mockImplementationOnce(gone);
	const { container } = draw();
	await fireEvent.click(await screen.findByRole('tab', { name: BAZDID.mapIran }));
	await again();
	await waitFor(() => expect(container.querySelector('path[data-code="IR-23"]')).not.toBeNull());
});

// After a release the old file is gone: asking for it again cannot help, a new page can.
it('gone for good: the second press loads the page anew, and nothing does it by itself', async () => {
	load.world.mockImplementation(gone);
	draw();
	await again();
	await waitFor(() => expect(load.world).toHaveBeenCalledTimes(2));
	await screen.findByRole('alert');
	expect(load.reload).not.toHaveBeenCalled();
	await again();
	expect(load.reload).toHaveBeenCalledTimes(1);
});

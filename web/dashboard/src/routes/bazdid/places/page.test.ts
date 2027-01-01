import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

const nav = vi.hoisted(() => ({ url: new URL('http://x/') }));
vi.mock('$app/state', () => ({ page: nav }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/bazdid', async (original) => ({ ...(await original<typeof import('$lib/api/bazdid')>()), places: vi.fn() }));

vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn() }));

import { siteInfo } from '$lib/api/site';
import * as api from '$lib/api/bazdid';
import { BAZDID } from '$lib/messages/bazdid';
import { settle } from '$lib/testing/drawing';
import Page from './+page.svelte';
import { warmViews } from '$lib/view/registry';

// Some tests look right after drawing: every view's code is here first, whichever test runs first.
beforeAll(async () => void (await warmViews()));

/** What the visit places page does today: see `../paths/page.test.ts`. */
globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const range = { from: '2026-12-02', to: '2026-12-08' };
const TEHRAN: api.PlaceRow = { province: 'IR-23', city: null, country: 'IR', views: 100, visitors: 50 };
const GERMANY: api.PlaceRow = { province: '', city: null, country: 'DE', views: 5, visitors: 5 };
const answer = (rows: api.PlaceRow[], more = 0) => ({ range, rows, more });
const NOTES = [BAZDID.placeNote, BAZDID.botNote, BAZDID.attribution];

const site = (country?: string) => vi.mocked(siteInfo).mockResolvedValue({ site_name: 's', operator_name: 'o', bale_bot: false, country });

beforeEach(() => {
	vi.resetAllMocks();
	site('IR');
	nav.url = new URL('http://x/bazdid/places?from=2026-12-02&to=2026-12-08');
	vi.mocked(api.places).mockResolvedValue(answer([TEHRAN, GERMANY]));
});

describe('visit places, as it is today', () => {
	it('the map, then the list, then three notes; one read over the range for both', async () => {
		render(Page);
		await screen.findByRole('grid', { name: BAZDID.placeList });
		await settle();
		const titles = screen.getAllByRole('heading').map((h) => h.textContent?.trim());
		expect(titles.indexOf(BAZDID.map)).toBeGreaterThanOrEqual(0);
		expect(titles.indexOf(BAZDID.map)).toBeLessThan(titles.indexOf(BAZDID.placeList));
		for (const n of NOTES) expect(screen.getByText(n)).toBeInTheDocument();
		expect(vi.mocked(api.places).mock.calls).toEqual([[{ from: '2026-12-02', to: '2026-12-08', limit: 200 }]]);
	});

	it('the world is shown first, and Iran at a press', async () => {
		render(Page);
		expect(await screen.findByRole('tab', { name: BAZDID.mapWorld })).toHaveAttribute('aria-selected', 'true');
		await fireEvent.click(screen.getByRole('tab', { name: BAZDID.mapIran }));
		await waitFor(() => expect(screen.getByRole('tab', { name: BAZDID.mapIran })).toHaveAttribute('aria-selected', 'true'));
	});

	it('no visit from Iran: its map says so, the world stands', async () => {
		vi.mocked(api.places).mockResolvedValue(answer([GERMANY]));
		render(Page);
		await fireEvent.click(await screen.findByRole('tab', { name: BAZDID.mapIran }));
		expect(await screen.findByText(BAZDID.mapIranNone)).toBeInTheDocument();
	});

	it('waiting: both titles and the notes stand, nothing is said to be empty', () => {
		vi.mocked(api.places).mockImplementation(() => new Promise<never>(() => {}));
		const { container } = render(Page);
		expect(screen.getByRole('heading', { name: BAZDID.map })).toBeInTheDocument();
		expect(screen.getByRole('heading', { name: BAZDID.placeList })).toBeInTheDocument();
		expect(container.querySelectorAll('[aria-busy="true"]')).toHaveLength(2);
		expect(screen.queryByText(BAZDID.emptyTitle)).toBeNull();
		for (const n of NOTES) expect(screen.getByText(n)).toBeInTheDocument();
	});

	it('nothing in the period: the map and the list say so and why; no tabs', async () => {
		vi.mocked(api.places).mockResolvedValue(answer([]));
		render(Page);
		await waitFor(() => expect(screen.getAllByText(BAZDID.emptyTitle)).toHaveLength(2));
		expect(screen.getAllByText(BAZDID.emptyWhy)).toHaveLength(2);
		expect(screen.queryByRole('tab')).toBeNull();
	});

	it('failed: both say so, and one press asks again for both', async () => {
		vi.mocked(api.places).mockRejectedValueOnce(new Error('down'));
		render(Page);
		await waitFor(() => expect(screen.getAllByRole('alert')).toHaveLength(2));
		await fireEvent.click(within(screen.getAllByRole('alert')[0]).getByRole('button'));
		expect(await screen.findByRole('grid', { name: BAZDID.placeList })).toBeInTheDocument();
		expect(screen.queryByRole('alert')).toBeNull();
		expect(api.places).toHaveBeenCalledTimes(2);
	});

	it('says how many rows were left out', async () => {
		vi.mocked(api.places).mockResolvedValue(answer([TEHRAN], 12));
		render(Page);
		expect((await screen.findAllByText(BAZDID.more('۱۲'))).length).toBeGreaterThan(0);
	});
});

/** What is new with the document: the country is the site's own. */
describe('visit places, by the site it is on', () => {
	const drawn = async (container: HTMLElement) => {
		await waitFor(() => expect(container.querySelector('path[data-code="DE"]')).not.toBeNull());
		expect(screen.getByRole('grid', { name: BAZDID.placeList })).toBeInTheDocument();
	};

	it('a site in a country without a map here: the world alone, no tab, the list under it', async () => {
		site('PT');
		vi.mocked(api.places).mockResolvedValue(answer([TEHRAN, GERMANY, { province: 'PT-11', city: null, country: 'PT', views: 40, visitors: 9 }]));
		const { container } = render(Page);
		await drawn(container);
		expect(screen.queryByRole('tab')).toBeNull();
		expect(container.querySelector('path[data-code="PT"]')).toHaveAttribute('data-step', '1');
	});

	it('a server that does not say its country, or cannot be asked: the world alone, no guess', async () => {
		site(undefined);
		const first = render(Page);
		await drawn(first.container);
		expect(screen.queryByRole('tab')).toBeNull();
		first.unmount();
		vi.mocked(siteInfo).mockRejectedValue(new Error('down'));
		const second = render(Page);
		await drawn(second.container);
		expect(screen.queryByRole('tab')).toBeNull();
	});

	it('the map says it too when rows were left out', async () => {
		vi.mocked(api.places).mockResolvedValue(answer([TEHRAN], 12));
		render(Page);
		await waitFor(() => expect(screen.getAllByText(BAZDID.more('۱۲'))).toHaveLength(2));
	});
});

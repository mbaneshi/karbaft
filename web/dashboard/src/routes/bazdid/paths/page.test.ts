import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

const nav = vi.hoisted(() => ({ url: new URL('http://x/') }));
vi.mock('$app/state', () => ({ page: nav }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/bazdid', async (original) => ({ ...(await original<typeof import('$lib/api/bazdid')>()), pages: vi.fn(), paths: vi.fn() }));

import * as api from '$lib/api/bazdid';
import { BAZDID } from '$lib/messages/bazdid';
import { settle } from '$lib/testing/drawing';
import Page from './+page.svelte';
import { warmViews } from '$lib/view/registry';

// Some tests look right after drawing: every view's code is here first, whichever test runs first.
beforeAll(async () => void (await warmViews()));

/**
 * What the visit paths page does today, held by what a person sees and by what
 * is asked, so the same tests hold for a page drawn from a document.
 */
globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const range = { from: '2026-12-02', to: '2026-12-08' };
const FLOWS: api.Paths = { range, sessions: 40, avg_session_seconds: 130, flows: [{ steps: ['/', '/services', '/contact'], sessions: 9 }] };
const ENDS: api.Report<api.PageRow> = {
	range,
	more: 0,
	rows: [
		{ path: '/', views: 120, visitors: 70, avg_seconds: 30, entries: 60, exits: 10 },
		{ path: '/contact', views: 30, visitors: 20, avg_seconds: 30, entries: 0, exits: 25 }
	]
};
const never = () => new Promise<never>(() => {});
const TITLES = [BAZDID.entryPages, BAZDID.flows, BAZDID.exitPages];
const headings = () => screen.getAllByRole('heading').map((h) => h.textContent?.trim()).filter((t) => TITLES.includes(t ?? ''));
const totals = () => screen.queryByRole('article', { name: BAZDID.sessionsTitle });

beforeEach(() => {
	vi.resetAllMocks();
	nav.url = new URL('http://x/bazdid/paths?from=2026-12-02&to=2026-12-08');
	vi.mocked(api.paths).mockResolvedValue(FLOWS);
	vi.mocked(api.pages).mockResolvedValue(ENDS);
});

describe('visit paths, as it is today', () => {
	it('entry pages, then the flows, then exit pages; two reads, each asked once over the range', async () => {
		render(Page);
		await screen.findByRole('grid', { name: BAZDID.flows });
		await settle();
		expect(headings()).toEqual(TITLES);
		const asked = { from: '2026-12-02', to: '2026-12-08', limit: 200 };
		expect(vi.mocked(api.paths).mock.calls).toEqual([[asked]]);
		expect(vi.mocked(api.pages).mock.calls).toEqual([[asked]]);
	});

	it('the two totals: how many visits, and how long one took', async () => {
		render(Page);
		expect(await screen.findByRole('article', { name: BAZDID.sessionsTitle })).toHaveTextContent('۴۰');
		expect(screen.getByRole('article', { name: BAZDID.avgSession })).toHaveTextContent('۲:۱۰');
		expect(screen.getByText(BAZDID.flowsDesc)).toBeInTheDocument();
	});

	it('waiting: the three titles stand, nothing is said to be empty, no total', async () => {
		vi.mocked(api.paths).mockImplementation(never);
		vi.mocked(api.pages).mockImplementation(never);
		const { container } = render(Page);
		expect(headings()).toEqual(TITLES);
		expect(container.querySelectorAll('[aria-busy="true"]')).toHaveLength(3);
		expect(screen.queryByText(BAZDID.emptyTitle)).toBeNull();
		expect(totals()).toBeNull();
	});

	it('one read that has answered is shown while the other is awaited', async () => {
		vi.mocked(api.paths).mockImplementation(never);
		const { container } = render(Page);
		await screen.findByRole('grid', { name: BAZDID.entryPages });
		expect(screen.getByRole('grid', { name: BAZDID.exitPages })).toBeInTheDocument();
		expect(container.querySelectorAll('[aria-busy="true"]')).toHaveLength(1);
	});

	it('nothing in the period: all three say so and why, and there is no total of zero', async () => {
		vi.mocked(api.paths).mockResolvedValue({ range, sessions: 0, avg_session_seconds: 0, flows: [] });
		vi.mocked(api.pages).mockResolvedValue({ range, more: 0, rows: [] });
		render(Page);
		await waitFor(() => expect(screen.getAllByText(BAZDID.emptyTitle)).toHaveLength(3));
		expect(screen.getAllByText(`${BAZDID.emptyPaths} ${BAZDID.emptyWhy}`)).toHaveLength(3);
		expect(totals()).toBeNull();
	});

	it('the flows failed: only they say so, and trying again asks only for them', async () => {
		vi.mocked(api.paths).mockRejectedValueOnce(new Error('down'));
		render(Page);
		const alert = await screen.findByRole('alert');
		await screen.findByRole('grid', { name: BAZDID.entryPages });
		expect(screen.getAllByRole('alert')).toHaveLength(1);
		expect(totals()).toBeNull();
		await fireEvent.click(within(alert).getByRole('button'));
		expect(await screen.findByRole('grid', { name: BAZDID.flows })).toBeInTheDocument();
		expect(api.paths).toHaveBeenCalledTimes(2);
		expect(api.pages).toHaveBeenCalledTimes(1);
	});

	it('the pages failed: entries and exits say so, the flows and totals stand', async () => {
		vi.mocked(api.pages).mockRejectedValueOnce(new Error('down'));
		render(Page);
		await screen.findByRole('grid', { name: BAZDID.flows });
		const alerts = await screen.findAllByRole('alert');
		expect(alerts).toHaveLength(2);
		expect(totals()).not.toBeNull();
		await fireEvent.click(within(alerts[0]).getByRole('button'));
		expect(await screen.findByRole('grid', { name: BAZDID.exitPages })).toBeInTheDocument();
		expect(screen.queryByRole('alert')).toBeNull();
		expect(api.paths).toHaveBeenCalledTimes(1);
	});
});

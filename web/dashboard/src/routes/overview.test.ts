import { render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/overview', () => ({ siteOverview: vi.fn() }));
vi.mock('$lib/api/onboarding', () => ({ onboarding: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/wallet', async (orig) => {
	const real = await orig<typeof import('$lib/api/wallet')>();
	return { ...real, wallet: vi.fn() };
});
vi.mock('$lib/api/site', async (orig) => {
	const real = await orig<typeof import('$lib/api/site')>();
	return { ...real, siteInfo: vi.fn() };
});
vi.mock('$lib/api/bazdid', async (orig) => {
	const real = await orig<typeof import('$lib/api/bazdid')>();
	return { ...real, overview: vi.fn() };
});

import { Problem } from '$lib/api';
import * as bazdid from '$lib/api/bazdid';
import * as mods from '$lib/api/modules';
import * as onb from '$lib/api/onboarding';
import * as ov from '$lib/api/overview';
import * as site from '$lib/api/site';
import * as wallet from '$lib/api/wallet';
import { ONBOARDING as TO } from '$lib/messages/onboarding';
import { OVERVIEW as T } from '$lib/messages/overview';
import type { WalletStatus } from '$lib/types';
import Page from './SiteOverview.svelte';

// jsdom has no ResizeObserver (Svelte's bind:clientWidth uses it); charts fall back to 640 px.
globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const healthy: ov.SiteOverview = {
	health: {
		level: 'healthy',
		checks: ['write_probe', 'migrations', 'audit', 'tasks'].map((name) => ({ name, state: 'ok' }))
	},
	version: { version: '0.11.0', build: 'abc123def456' },
	migrations: { applied: 21, carried: 21, last_version: 21, last_at: '2026-12-09T08:15:00.000Z' },
	backup: { last_at: '2026-12-08T02:00:00.000Z', overdue: false },
	services: {
		ai: { configured: true, providers: ['avalai'] },
		sms: { configured: false, providers: [] },
		bale: { own_bot: false, linked: true },
		payments: { configured: true, test_mode: true }
	},
	outbox: { pending: 0, failed: 0, failed_24h: 0, stuck: false, waiting_since: null },
	spend: { month_from: '2026-11-22', month_rial: 48000 }
};

const money: WalletStatus = {
	mode: 'prepaid',
	balance_rial: 250000,
	held_rial: 0,
	available_rial: 250000,
	holds: [],
	totals: [],
	prices: { ai_hold_rial: 0, min_charge_rial: 0, ai_markup_percent: 0, ai_models: [], units: [] },
	prices_source: 'default'
};

const days = ['2026-12-02', '2026-12-03', '2026-12-04', '2026-12-05', '2026-12-06', '2026-12-07', '2026-12-08'];
const visits: bazdid.Overview = {
	range: { from: days[0], to: days[6] },
	totals: { visitors: 70, views: 140, avg_seconds: 30, bounce_rate: 0.4 },
	trend: days.map((day, i) => ({ day, visitors: i + 5, views: 2 * (i + 5) })),
	previous: null
};

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(site.siteInfo).mockResolvedValue({ site_name: 'کافه نمونه', operator_name: 'x', bale_bot: true });
	vi.mocked(wallet.wallet).mockResolvedValue(money);
	vi.mocked(bazdid.overview).mockResolvedValue(visits);
	vi.mocked(mods.modules).mockResolvedValue([]);
	// The checklist is not what these tests are about: by default it is not shown.
	vi.mocked(onb.onboarding).mockRejectedValue(new Problem({ status: 403, title: 'forbidden', detail: '', code: 'auth.forbidden' }));
	localStorage.clear();
	sessionStorage.clear();
});

describe('dashboard home (site overview)', () => {
	it('shows health, version, backup and migration in Persian', async () => {
		vi.mocked(ov.siteOverview).mockResolvedValue(healthy);
		render(Page);
		const status = await screen.findByTestId('status');
		expect(within(status).getByTestId('health')).toHaveTextContent(T.levels.healthy);
		expect(status).toHaveTextContent('۰.۱۱.۰');
		expect(status).toHaveTextContent(T.migrationNumber('۲۱'));
		// Jalali year in Persian digits, never a Latin date.
		expect(status).toHaveTextContent('۱۴۰۵');
		expect(status.textContent).not.toMatch(/2026/);
	});

	it('lists the four services with their state, each linking to its page', async () => {
		vi.mocked(ov.siteOverview).mockResolvedValue(healthy);
		render(Page);
		const list = await screen.findByTestId('services');
		const links = within(list).getAllByRole('link');
		expect(links.map((a) => a.getAttribute('href'))).toEqual(['/admin/settings/brain', '/admin/end-users', '/admin/account', '/admin/wallet']);
		expect(links[0]).toHaveTextContent(T.connected);
		expect(links[1]).toHaveTextContent(T.notConfigured);
		expect(links[2]).toHaveTextContent(T.linked);
		expect(links[3]).toHaveTextContent(T.testMode);
		// Provider ids are not shown (and secrets never reach the page).
		expect(list).not.toHaveTextContent('avalai');
	});

	it('never says all were sent while a message is still waiting', async () => {
		vi.mocked(ov.siteOverview).mockResolvedValue({ ...healthy, outbox: { ...healthy.outbox, pending: 2, waiting_since: '2026-12-22T08:00:00Z' } });
		render(Page);
		await waitFor(() => expect(screen.getByTestId('failed')).toHaveTextContent('۲ پیام هنوز فرستاده نشده'));
		expect(screen.getByTestId('failed')).not.toHaveTextContent(T.failedNone);
	});

	it('shows balance, this month’s spend, today’s visitors and failed sends as links', async () => {
		vi.mocked(ov.siteOverview).mockResolvedValue({ ...healthy, outbox: { ...healthy.outbox, failed: 3 } });
		render(Page);
		await waitFor(() => expect(screen.getByTestId('spend')).toHaveTextContent('۴۸٬۰۰۰'));
		expect(screen.getByTestId('balance')).toHaveTextContent('۲۵۰٬۰۰۰');
		expect(screen.getByTestId('balance')).toHaveAttribute('href', '/admin/wallet');
		expect(screen.getByTestId('spend')).toHaveAttribute('href', '/admin/usage');
		expect(screen.getByTestId('today')).toHaveTextContent('۱۱');
		expect(screen.getByTestId('today')).toHaveAttribute('href', '/admin/bazdid');
		expect(screen.getByTestId('failed')).toHaveTextContent('۳');
		expect(screen.getByTestId('failed')).toHaveAttribute('href', '/admin/outbox');
		expect(within(screen.getByTestId('week')).getAllByText(T.week).length).toBeGreaterThan(0);
	});

	it('says when requests arrive but nobody is alerted, and leads to the notifications page', async () => {
		vi.mocked(ov.siteOverview).mockResolvedValue({
			...healthy,
			health: { level: 'degraded', checks: healthy.health.checks },
			alerts: { unheard: true }
		});
		render(Page);
		const status = await screen.findByTestId('status');
		expect(status).toHaveTextContent(T.alertsUnheard);
		expect(within(status).getByRole('link', { name: new RegExp(T.health) })).toHaveAttribute(
			'href',
			'/admin/settings/notify'
		);
	});

	it('where the shop is on, says that orders are missed too', async () => {
		vi.mocked(mods.modules).mockResolvedValue([{ id: 'shop', enabled: true, entities: [{ type: 'shop_product' }] } as never]);
		vi.mocked(ov.siteOverview).mockResolvedValue({ ...healthy, health: { level: 'degraded', checks: healthy.health.checks }, alerts: { unheard: true } });
		render(Page);
		const status = await screen.findByTestId('status');
		await waitFor(() => expect(status).toHaveTextContent(T.alertsUnheardShop));
		expect(status).not.toHaveTextContent(T.alertsUnheard);
	});

	it('names what needs attention when the site is not healthy', async () => {
		vi.mocked(ov.siteOverview).mockResolvedValue({
			...healthy,
			health: { level: 'degraded', checks: healthy.health.checks },
			outbox: { pending: 0, failed: 2, failed_24h: 2, stuck: false, waiting_since: null },
			backup: { last_at: '2026-12-01T02:00:00.000Z', overdue: true }
		});
		render(Page);
		const status = await screen.findByTestId('status');
		expect(within(status).getByTestId('health')).toHaveTextContent(T.levels.degraded);
		expect(status).toHaveTextContent(T.outboxFailed);
		expect(status).toHaveTextContent(T.backupOverdue);
		expect(status).toHaveTextContent(T.backupLate);
	});

	it('tells a non-owner the status is for the owner, and still shows visits', async () => {
		vi.mocked(ov.siteOverview).mockRejectedValue(new Problem({ status: 403, title: 'forbidden', detail: '', code: 'auth.forbidden' }));
		render(Page);
		expect(await screen.findByTestId('owner-only')).toHaveTextContent(T.ownerOnly);
		expect(screen.queryByTestId('services')).not.toBeInTheDocument();
		await waitFor(() => expect(screen.getByTestId('today')).toHaveTextContent('۱۱'));
	});

	it('shows the owner the first-run checklist above the status', async () => {
		vi.mocked(ov.siteOverview).mockResolvedValue(healthy);
		vi.mocked(onb.onboarding).mockResolvedValue({
			done: 0,
			total: 1,
			steps: [{ key: 'name', done: false, href: '/settings/site', skippable: false }]
		});
		render(Page);
		const card = await screen.findByTestId('onboarding');
		expect(card).toHaveTextContent(TO.title);
		expect(within(card).getByRole('link', { name: new RegExp(`^${TO.doIt}`) })).toHaveAttribute('href', '/admin/settings/site');
		expect(card.compareDocumentPosition(await screen.findByTestId('status')) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('someone who is not the owner sees no checklist and no extra notice', async () => {
		vi.mocked(ov.siteOverview).mockRejectedValue(new Problem({ status: 403, title: 'forbidden', detail: '', code: 'auth.forbidden' }));
		render(Page);
		expect(await screen.findByTestId('owner-only')).toHaveTextContent(T.ownerOnly);
		await waitFor(() => expect(onb.onboarding).toHaveBeenCalled());
		expect(screen.queryByTestId('onboarding')).not.toBeInTheDocument();
		expect(screen.queryByText(TO.title)).not.toBeInTheDocument();
		expect(screen.getAllByText(T.ownerOnly)).toHaveLength(1);
		expect(screen.queryByRole('alert')).not.toBeInTheDocument();
	});

	it('a failing checklist draws nothing and does not blank the page', async () => {
		vi.mocked(ov.siteOverview).mockResolvedValue(healthy);
		vi.mocked(onb.onboarding).mockRejectedValue(new Error('boom'));
		render(Page);
		expect(await screen.findByTestId('status')).toBeInTheDocument();
		expect(screen.queryByTestId('onboarding')).not.toBeInTheDocument();
	});
});

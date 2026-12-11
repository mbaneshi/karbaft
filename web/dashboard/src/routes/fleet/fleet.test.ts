import { render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/fleet', async (orig) => {
	const real = await orig<typeof import('$lib/api/fleet')>();
	return { ...real, fleetStatus: vi.fn() };
});

import * as api from '$lib/api/fleet';
import { FLEET } from '$lib/messages/fleet';
import Page from './+page.svelte';

const NOW = new Date('2026-12-11T12:00:00.000Z');
const ago = (min: number) => new Date(NOW.getTime() - min * 60_000).toISOString();

function host(over: Partial<api.HostRow> = {}, diskFree: number | null = 50 * 1024 ** 3): api.HostRow {
	return {
		host_id: 'arvan-1',
		received_at: ago(1),
		ok: true,
		error: null,
		last_ok_at: ago(1),
		report: {
			protocol: 'v1',
			agent_version: '0.1.0',
			host_id: 'arvan-1',
			generated_at: ago(1),
			disk_free_bytes: diskFree,
			sites: [
				{ site: 'clinic', domain: 'clinic.example.ir', unit: 'karb@clinic', version: '0.12.0', ready: true, newest_backup_at: ago(90) },
				{ site: 'shop', domain: 'shop.example.ir', unit: 'karb@shop', version: null, ready: false, newest_backup_at: null }
			],
			offsite: { sent_at: ago(300), sites: ['clinic'] }
		},
		...over
	};
}

const set = (hosts: api.HostRow[]) => vi.mocked(api.fleetStatus).mockResolvedValue({ stale_after_secs: 900, hosts });

beforeEach(() => {
	vi.resetAllMocks();
	vi.useFakeTimers({ toFake: ['Date'] });
	vi.setSystemTime(NOW);
});
afterEach(() => vi.useRealTimers());

describe('customer sites page', () => {
	it('renders sites per host', async () => {
		set([host()]);
		render(Page);
		await screen.findByText('clinic.example.ir');
		expect(screen.getByText('shop.example.ir')).toBeInTheDocument();
		// «آماده» is also the column header.
		expect(screen.getAllByText(FLEET.ready)).toHaveLength(2);
		expect(screen.getByText(FLEET.notReady)).toBeInTheDocument();
		expect(screen.getByText(FLEET.has)).toBeInTheDocument();
		expect(screen.getByText(FLEET.hasNot)).toBeInTheDocument();
		expect(screen.queryByTestId('host-stale')).not.toBeInTheDocument();
		expect(screen.queryByTestId('host-error')).not.toBeInTheDocument();
	});

	it('stale host shows silence label', async () => {
		set([host({ last_ok_at: ago(20) })]);
		render(Page);
		const el = await screen.findByTestId('host-stale');
		expect(el).toHaveTextContent(FLEET.silent);
		expect(el).toHaveTextContent('۲۰ دقیقه پیش');
	});

	it('a stale host dims its last-ok sites and keeps ready badges neutral', async () => {
		set([host({ last_ok_at: ago(20) })]);
		render(Page);
		await screen.findByTestId('host-stale');
		const table = screen.getByTestId('sites-dimmed');
		expect(table.classList.contains('dimmed')).toBe(true);
		expect(table.querySelector('.badge.success')).toBeNull();
		expect(table.querySelector('.badge.danger')).toBeNull();
		expect(screen.queryByTestId('sites')).not.toBeInTheDocument();
	});

	it('host error shows badge not red sites', async () => {
		set([host({ ok: false, error: 'auth', received_at: ago(1), last_ok_at: ago(2) })]);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('host-error')).toHaveTextContent('امضا پذیرفته نشد'));
		const table = screen.getByTestId('sites-dimmed');
		expect(table).toHaveTextContent('clinic.example.ir');
		// Ready stays what the last healthy report said, and is never painted red.
		expect(table).toHaveTextContent(FLEET.ready);
		expect(table.querySelector('.badge.danger')).toBeNull();
		expect(table).toHaveTextContent(FLEET.notReady); // shop, from the last healthy report, stays neutral
		const notReady = [...table.querySelectorAll('.badge')].find((b) => b.textContent === FLEET.notReady);
		expect(notReady).toBeDefined();
		expect(notReady!.classList.contains('danger')).toBe(false);
		expect(screen.getByTestId('last-healthy')).toHaveTextContent(FLEET.lastHealthy);
		expect(screen.queryByTestId('host-stale')).not.toBeInTheDocument();
	});

	it('shows both error and silence when both are true, with the http code in Persian digits', async () => {
		set([host({ ok: false, error: 'http 502', last_ok_at: ago(60) })]);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('host-error')).toHaveTextContent('خطای سرور ۵۰۲'));
		expect(screen.getByTestId('host-stale')).toHaveTextContent(FLEET.silent);
	});

	it('shows an unreadable disk (null) as unknown, without a warning', async () => {
		set([host({}, null)]);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('disk')).toHaveTextContent(FLEET.diskUnknown));
		expect(screen.getByTestId('disk').querySelector('.badge')).toBeNull();
	});

	it('shows a real zero free disk as 0 with the warning tone (a full disk)', async () => {
		set([host({}, 0)]);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('disk')).toHaveTextContent('۰'));
		expect(screen.getByTestId('disk')).not.toHaveTextContent(FLEET.diskUnknown);
		expect(screen.getByTestId('disk').querySelector('.badge.warning')).not.toBeNull();
	});

	it('a configured host with no report yet is silent, with the no-report message and no error badge', async () => {
		set([{ host_id: 'new-box', received_at: null, ok: false, error: null, report: null, last_ok_at: null }]);
		render(Page);
		const el = await screen.findByTestId('host-stale');
		expect(el.textContent?.trim()).toBe(FLEET.silent);
		expect(screen.getByTestId('last-healthy')).toHaveTextContent(FLEET.noReportYet);
		expect(screen.queryByTestId('host-error')).not.toBeInTheDocument();
		expect(screen.queryByText(`${FLEET.lastReport}:`, { exact: false })).not.toBeInTheDocument();
		expect(document.querySelector('table')).toBeNull();
	});

	it('an ok host whose stored report is unreadable still shows the error badge', async () => {
		set([host({ ok: true, error: 'stored report unreadable: missing field', report: null })]);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('host-error')).toHaveTextContent(FLEET.errorLabel('stored')!));
		expect(document.querySelector('table')).toBeNull();
	});

	it('shows a dash for offsite when the agent reports none', async () => {
		const h = host();
		h.report!.offsite = null;
		set([h]);
		render(Page);
		await screen.findByText('clinic.example.ir');
		expect(screen.queryByText(FLEET.has)).not.toBeInTheDocument();
		expect(screen.queryByText(FLEET.hasNot)).not.toBeInTheDocument();
	});

	it('empty state', async () => {
		set([]);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('empty')).toHaveTextContent(FLEET.empty));
	});
});

describe('badge tones and edge cases', () => {
	const notReadyBadge = () => [...document.querySelectorAll('.badge')].find((b) => b.textContent === FLEET.notReady);

	it('positive control: an ok host paints a not-ready site danger', async () => {
		set([host()]);
		render(Page);
		await screen.findByText('shop.example.ir');
		expect(notReadyBadge()!.classList.contains('danger')).toBe(true);
	});

	it('the same site under a failing host is not danger', async () => {
		set([host({ ok: false, error: 'unreachable' })]);
		render(Page);
		await screen.findByText('shop.example.ir');
		expect(notReadyBadge()!.classList.contains('danger')).toBe(false);
	});

	it('drops an appended note and shows the leading kind', async () => {
		set([host({ ok: false, error: 'decode; stored report unreadable: x' })]);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('host-error')).toHaveTextContent('پاسخ نامعتبر'));
		expect(screen.getByTestId('host-error')).not.toHaveTextContent('stored');
	});

	it('labels each error kind, and falls back to the raw text', async () => {
		const cases: [string, string][] = [
			['unreachable', 'دسترس‌ناپذیر'],
			['auth', 'امضا پذیرفته نشد (ساعت سرور را بررسی کنید)'],
			['mismatch', 'سرور دیگری پاسخ داد'],
			['http 502', 'خطای سرور ۵۰۲'],
			['weird', 'weird']
		];
		for (const [error, label] of cases) {
			set([host({ ok: false, error })]);
			const { unmount } = render(Page);
			await waitFor(() => expect(screen.getByTestId('host-error')).toHaveTextContent(label));
			unmount();
		}
	});

	it('a never-healthy host is silent without an age, with the never-healthy message', async () => {
		set([host({ ok: false, error: 'unreachable', last_ok_at: null, report: null })]);
		render(Page);
		const el = await screen.findByTestId('host-stale');
		expect(el.textContent?.trim()).toBe(FLEET.silent);
		expect(screen.getByTestId('last-healthy')).toHaveTextContent(FLEET.neverHealthy);
	});

	it('ok=false with no report: error badge, no table, no crash', async () => {
		set([host({ ok: false, error: 'auth', report: null })]);
		render(Page);
		await screen.findByTestId('host-error');
		expect(document.querySelector('table')).toBeNull();
	});

	it('backup column shows the Jalali date and an age', async () => {
		set([host()]);
		render(Page);
		await screen.findByText('clinic.example.ir');
		const cell = screen.getByText('clinic.example.ir').closest('tr')!.children[4];
		expect(cell.textContent).toContain('۱۴۰۵');
		expect(cell.textContent).toContain('۱ ساعت پیش');
	});
});

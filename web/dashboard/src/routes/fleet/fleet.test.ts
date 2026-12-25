import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/fleet', async (orig) => {
	const real = await orig<typeof import('$lib/api/fleet')>();
	return { ...real, fleetStatus: vi.fn(), siteUsageDays: vi.fn(), workSummary: vi.fn() };
});
vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn(), createEntity: vi.fn() }));

import * as api from '$lib/api/fleet';
import * as ents from '$lib/api/entities';
import { FLEET, minutesText } from '$lib/messages/fleet';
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

type Reg = { id: string; data: Record<string, unknown> };
const reg = (items: Reg[]) =>
	vi.mocked(ents.listEntities).mockResolvedValue({ items: items.map((i) => ({ ...i, version: 1 })), next: null } as never);
const CLINIC: Reg = { id: 'r1', data: { site_id: 'clinic', host_id: 'arvan-1', brand: 'houshkar', domain: 'clinic.example.ir' } };

const set = (hosts: api.HostRow[]) => vi.mocked(api.fleetStatus).mockResolvedValue({ stale_after_secs: 900, zone: null, hosts });

beforeEach(() => {
	vi.resetAllMocks();
	reg([]);
	vi.mocked(api.workSummary).mockResolvedValue({ sites: [], live: 0, middle_person_minutes: null, middle_days: null });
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
		expect(screen.getAllByText(FLEET.ready)).toHaveLength(1);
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
		// The first word says a person is needed; "not ready" moves to the small line.
		const first = screen.getAllByTestId('site-state')[0];
		expect(first.textContent?.trim()).toBe(FLEET.needsPerson);
		expect(first.querySelector('.badge')!.classList.contains('danger')).toBe(true);
		expect(notReadyBadge()).toBeUndefined();
		expect(first.parentElement!.textContent).toContain(FLEET.notReady);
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
		const cell = screen.getByText('clinic.example.ir').closest('tr')!.children[3];
		expect(cell.textContent).toContain('۱۴۰۵');
		expect(cell.textContent).toContain('۱ ساعت پیش');
	});
});

describe('site list: links, registry, status', () => {
	it('links the address to the site and to its /admin', async () => {
		set([host()]);
		render(Page);
		const link = await screen.findByRole('link', { name: 'clinic.example.ir' });
		expect(link).toHaveAttribute('href', 'https://clinic.example.ir');
		const row = link.closest('tr')!;
		const admin = row.querySelector('a[href="https://clinic.example.ir/admin"]');
		expect(admin).not.toBeNull();
		expect(admin).toHaveTextContent(FLEET.openAdmin);
	});

	it('does not build a link from an unsafe domain', async () => {
		const h = host();
		h.report!.sites[0].domain = 'javascript:alert(1)';
		set([h]);
		render(Page);
		await screen.findByText('javascript:alert(1)');
		expect(document.querySelector('a[href^="javascript"]')).toBeNull();
	});

	it('shows the brand of the registered customer record, matched by site id', async () => {
		reg([CLINIC]);
		set([host()]);
		render(Page);
		await screen.findByText('هوشکار');
		const row = screen.getByText('هوشکار').closest('tr')!;
		expect(row).toHaveTextContent('clinic');
		expect(row.querySelector('a[href="/e/fleet_customer_site/r1"]')).not.toBeNull();
		expect(row).not.toHaveTextContent(FLEET.unregistered);
	});

	it('marks a site with no record as unregistered and creates it prefilled in one click', async () => {
		reg([CLINIC]);
		set([host()]);
		vi.mocked(ents.createEntity).mockResolvedValue({ id: 'r2', version: 1 });
		render(Page);
		const mark = await screen.findByText(FLEET.unregistered);
		const row = mark.closest('tr')!;
		expect(row).toHaveTextContent('shop');
		reg([CLINIC, { id: 'r2', data: { site_id: 'shop', host_id: 'arvan-1', brand: 'karbaft', domain: 'shop.example.ir' } }]);
		await fireEvent.click(row.querySelector('button')!);
		expect(ents.createEntity).toHaveBeenCalledWith('fleet_customer_site', {
			site_id: 'shop',
			host_id: 'arvan-1',
			brand: 'karbaft',
			domain: 'shop.example.ir'
		});
		await waitFor(() => expect(screen.queryByText(FLEET.unregistered)).not.toBeInTheDocument());
		expect(await screen.findByText('کاربافت')).toBeInTheDocument();
	});

	it('shows a create error and keeps the mark', async () => {
		set([host()]);
		vi.mocked(ents.createEntity).mockRejectedValue(new TypeError('x'));
		render(Page);
		const mark = (await screen.findAllByText(FLEET.unregistered))[0];
		await fireEvent.click(mark.closest('tr')!.querySelector('button')!);
		await screen.findByRole('alert');
		expect(screen.getAllByText(FLEET.unregistered).length).toBe(2);
	});

	it('when the registry cannot be read, says so and does not call every site unregistered', async () => {
		vi.mocked(ents.listEntities).mockRejectedValue(new TypeError('offline'));
		set([host()]);
		render(Page);
		await screen.findByText('clinic.example.ir');
		await screen.findByTestId('registry-error');
		expect(screen.queryByText(FLEET.unregistered)).not.toBeInTheDocument();
	});

	it('says the status in words: ready, not ready, unknown when the host is silent', async () => {
		set([host()]);
		const { unmount } = render(Page);
		await screen.findByText(FLEET.statusUp);
		expect(screen.getByText(FLEET.statusDown)).toBeInTheDocument();
		unmount();
		set([host({ last_ok_at: ago(20) })]);
		render(Page);
		await screen.findAllByText(FLEET.statusUnknown);
		expect(screen.getAllByText(FLEET.statusUp)[0].classList.contains('success')).toBe(false);
	});
});

describe('what a site uses', () => {
	const day: api.SiteDay = {
		day: '2026-12-11',
		memory_bytes: 10 * 1024 ** 2,
		memory_most_bytes: 20 * 1024 ** 2,
		memory_peak_bytes: 64 * 1024 ** 2,
		memory_high_bytes: 64 * 1024 ** 2,
		slowed: 3,
		cpu_used_nsec: 90e9,
		restarts: 0,
		data_bytes: 1024 ** 3,
		database_bytes: 1024 ** 2,
		warnings: ['memory_slowed']
	};

	it('says not reported for a host that sends no usage', async () => {
		set([host()]);
		render(Page);
		await screen.findByText('clinic.example.ir');
		expect(screen.getAllByTestId('no-usage')).toHaveLength(2);
		expect(screen.queryByTestId('usage')).not.toBeInTheDocument();
	});

	it('shows the numbers, a plain warning, and the month on request', async () => {
		const h = host({ today: { clinic: day } });
		h.report!.sites[0].usage = { memory_bytes: 10 * 1024 ** 2, memory_high_bytes: 64 * 1024 ** 2 };
		set([h]);
		vi.mocked(api.siteUsageDays).mockResolvedValue({ days: [day] });
		render(Page);
		const use = await screen.findByTestId('usage');
		expect(use).toHaveTextContent(FLEET.use.warnings.memory_slowed);
		// A number the host did not send is a dash, not zero.
		expect(use).toHaveTextContent(`${FLEET.use.disk}: ${FLEET.none}`);
		await fireEvent.click(screen.getByRole('button', { name: FLEET.use.month }));
		expect(await screen.findByTestId('days')).toBeInTheDocument();
		expect(api.siteUsageDays).toHaveBeenCalledWith('arvan-1', 'clinic');
	});

	it('puts the site that needs a person first, and says why', async () => {
		const h = host();
		const [clinic, shop] = h.report!.sites;
		h.report!.sites = [
			{ ...clinic, newest_backup_at: ago(90), care: { backup_timer: true, restored_at: ago(90) } },
			{ ...shop, ready: true, newest_backup_at: ago(90), care: { backup_timer: false } }
		];
		reg([{ ...CLINIC, data: { ...CLINIC.data, domain_expires_on: '2000-01-01' } }]);
		set([h]);
		render(Page);
		await screen.findByTestId('care-domain_ending');
		expect(screen.getByTestId('care-no_backup_timer').textContent).toContain('زمان‌بند پشتیبان ندارد');
		const names = screen.getAllByText(/^(clinic|shop)\.example\.ir$/).map((e) => e.textContent);
		expect(names).toHaveLength(2);
	});

	it('says nothing about care for a host that has gone silent', async () => {
		const h = host({ ok: false, error: 'unreachable' });
		h.report!.sites[0].care = { backup_timer: false };
		set([h]);
		render(Page);
		await screen.findByText('clinic.example.ir');
		expect(screen.queryByTestId('care-no_backup_timer')).toBeNull();
	});

	it('leads with the worst word, yellow for a site worth a look, green otherwise', async () => {
		const h = host();
		const [clinic, shop] = h.report!.sites;
		h.report!.sites = [
			{ ...clinic, care: { errors_24h: 3, restored_at: ago(90) } },
			{ ...shop, ready: true, newest_backup_at: ago(90), care: { restored_at: ago(90) } }
		];
		set([h]);
		render(Page);
		await screen.findByText('clinic.example.ir');
		expect(screen.getAllByTestId('site-state').map((e) => e.textContent?.trim())).toEqual([FLEET.needsLook, FLEET.statusUp]);
	});

	it("names the customer beside the site, from the record's business", async () => {
		reg([]);
		vi.mocked(ents.listEntities).mockImplementation((async (type: string) => ({
			items:
				type === 'crm_business'
					? [{ id: 'b1', version: 1, data: { name: 'کلینیک نمونه' } }]
					: [{ ...CLINIC, version: 1, data: { ...CLINIC.data, business_id: 'b1' } }],
			next: null
		})) as never);
		set([host()]);
		render(Page);
		expect((await screen.findByTestId('client')).textContent).toBe('کلینیک نمونه');
	});
});

describe('work per site', () => {
	const row = (over: Partial<api.SiteEffort>): api.SiteEffort => ({
		site: 'clinic', first_day: '2026-12-01', live_on: null, days: null,
		making_person: 90, making_assistant: 200, care_person: 0, care_assistant: 0, ...over
	});

	it('says there is no middle value while no site is live', async () => {
		set([]);
		vi.mocked(api.workSummary).mockResolvedValue({ sites: [row({})], live: 0, middle_person_minutes: null, middle_days: null });
		render(Page);
		expect(await screen.findByTestId('middle')).toHaveTextContent(FLEET.work.noLive);
		expect(screen.getByText(FLEET.work.notYet)).toBeInTheDocument();
		expect(screen.getByText(minutesText(90))).toBeInTheDocument();
	});

	it('shows the middle of the live sites and the care apart', async () => {
		set([]);
		vi.mocked(api.workSummary).mockResolvedValue({
			sites: [row({ live_on: '2026-12-03', days: 3, care_person: 15, care_assistant: 5 })],
			live: 1, middle_person_minutes: 90, middle_days: 3
		});
		render(Page);
		expect(await screen.findByTestId('middle')).toHaveTextContent(FLEET.work.middle(1, minutesText(90), 3));
		expect(screen.getByText(minutesText(20))).toBeInTheDocument();
	});

	it('offers another try when it cannot be read', async () => {
		set([]);
		vi.mocked(api.workSummary).mockRejectedValueOnce(new Error('down'));
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: FLEET.work.again }));
		expect(await screen.findByText(FLEET.work.none)).toBeInTheDocument();
	});
});

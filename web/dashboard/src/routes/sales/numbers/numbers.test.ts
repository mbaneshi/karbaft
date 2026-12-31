import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/reads', () => ({ screenRead: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
import * as commands from '$lib/api/commands';
import type { Payment } from '$lib/api/crm';
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import * as reads from '$lib/api/reads';
import { Problem } from '$lib/api';
import { answer, served } from './answer';
import { jalaliDay } from '$lib/jalali';
import { KIT_DATA } from '$lib/messages/kit-data';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import { SALES } from '../messages';
import type { EntityRow, ModuleInfo } from '$lib/types';
import { DAYS, GOAL_WON, WEEKS, addDays, atStage, bySource, commercial, conversions, daily, lastDays, totals, weekStart, weekly } from './logic';
import Numbers from './+page.svelte';
import { warmViews } from '$lib/view/registry';

beforeAll(async () => void (await warmViews()));

const TZ = 'Asia/Tehran';
// A Tuesday; the Iranian week it is in started on Saturday 2026-12-19.
const NOW = new Date('2026-12-22T09:00:00Z');
const row = (id: string, data: Record<string, unknown>): EntityRow => ({ id, version: 1, data });
const act = (id: string, kind: string, at: string) => row(id, { opportunity: 'o1', kind, occurred_at: at });

const ACTIVITIES = [
	act('a1', 'call', '2026-12-22T06:00:00Z'),
	act('a2', 'call', '2026-12-22T07:00:00Z'),
	act('a3', 'message', '2026-12-22T07:30:00Z'),
	act('a4', 'outreach_sent', '2026-12-21T07:30:00Z'),
	act('a5', 'reply', '2026-12-21T09:30:00Z'),
	act('a6', 'demo', '2026-12-20T09:30:00Z'),
	act('a7', 'note', '2026-12-22T09:30:00Z'),
	act('a8', 'link_opened', '2026-12-22T09:30:00Z'),
	// 23:30 UTC on the 14th is already the 15th in Tehran.
	act('a9', 'call', '2026-12-14T23:30:00Z'),
	act('a10', 'call', '2026-10-01T08:00:00Z'),
	act('a11', 'call', 'not a date')
];
const OPPS = [
	row('o1', { stage: 'contacted', demo_url: 'https://demo.example' }),
	row('o2', { stage: 'demo' }),
	row('o3', { stage: 'won', won_at: '2026-12-20T08:00:00Z', won_value_rial: 90_000_000 }),
	row('o4', { stage: 'onboarding', won_at: '2026-12-10T08:00:00Z', won_value_rial: 60_000_000 }),
	row('o5', { stage: 'won' }),
	row('o6', { stage: 'lost' })
];
// One deal in each of the fourteen stages, for the commercial counts.
const PIPE = [
	row('p1', { stage: 'discovered' }),
	row('p2', { stage: 'qualified' }),
	row('p3', { stage: 'demo_prepared', demo_url: 'https://demo.example' }),
	row('p4', { stage: 'ready_for_contact', demo_url: 'https://demo.example' }),
	row('p5', { stage: 'contacted' }),
	row('p6', { stage: 'responded' }),
	row('p7', { stage: 'meeting' }),
	row('p8', { stage: 'proposal' }),
	row('p9', { stage: 'negotiation' }),
	row('p10', { stage: 'payment_received' }),
	row('p11', { stage: 'onboarding' }),
	row('p12', { stage: 'delivered' }),
	row('p13', { stage: 'active' }),
	row('p14', { stage: 'lost', lost_reason: 'گران بود' }),
	row('p15', { stage: 'lost', lost_reason: ' گران بود ' }),
	row('p16', { stage: 'lost' }),
	// Two rows from before the list: a product demo after a meeting, and a closed contract.
	row('p17', { stage: 'demo' }),
	row('p18', { stage: 'won' })
];
const PIPE_ACTS = [
	row('x1', { opportunity: 'p5', kind: 'reply', occurred_at: '2026-12-21T08:00:00Z' }),
	row('x2', { opportunity: 'p14', kind: 'reply', occurred_at: '2026-12-21T08:00:00Z' }),
	row('x3', { opportunity: 'p7', kind: 'demo', occurred_at: '2026-12-21T08:00:00Z' }),
	row('x4', { opportunity: 'p7', kind: 'demo', occurred_at: '2026-12-22T08:00:00Z' })
];

describe('sales numbers logic', () => {
	it('moves days and finds the Saturday of a week', () => {
		expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
		expect(weekStart('2026-12-22')).toBe('2026-12-19');
		expect(weekStart('2026-12-19')).toBe('2026-12-19');
		expect(weekStart('2026-12-18')).toBe('2026-12-12');
	});
	it('lists the last days ending today in the site timezone', () => {
		const days = lastDays(NOW, TZ, DAYS);
		expect(days).toHaveLength(DAYS);
		expect(days[0]).toBe('2026-12-09');
		expect(days[DAYS - 1]).toBe('2026-12-22');
	});
	it('counts calls, messages, replies and demos per day, and nothing else', () => {
		const rows = daily(ACTIVITIES, lastDays(NOW, TZ, DAYS), TZ);
		const by = Object.fromEntries(rows.map((r) => [r.day, r]));
		expect(by['2026-12-22']).toMatchObject({ calls: 2, messages: 1, replies: 0, demos: 0 });
		expect(by['2026-12-21']).toMatchObject({ calls: 0, messages: 1, replies: 1 });
		expect(by['2026-12-20']).toMatchObject({ demos: 1 });
		expect(by['2026-12-15']).toMatchObject({ calls: 1 });
		expect(by['2026-12-14']).toMatchObject({ calls: 0 });
		expect(rows.reduce((s, r) => s + r.calls, 0)).toBe(3);
	});
	it('rolls weeks from Saturday and counts a won deal in the week it closed', () => {
		const rows = weekly(ACTIVITIES, OPPS, NOW, TZ, WEEKS);
		expect(rows).toHaveLength(WEEKS);
		expect(rows[WEEKS - 1]).toEqual({ week: '2026-12-19', calls: 2, messages: 2, replies: 1, demos: 1, won: 1 });
		expect(rows[WEEKS - 2]).toMatchObject({ week: '2026-12-12', calls: 1, won: 0 });
		expect(rows[WEEKS - 3]).toMatchObject({ week: '2026-12-05', won: 1 });
		expect(rows[0].week).toBe('2026-10-31');
	});
	it('totals deals as they stand and contacts over the period', () => {
		const t = totals(OPPS, daily(ACTIVITIES, lastDays(NOW, TZ, DAYS), TZ));
		expect(t).toEqual({ open: 2, withDemo: 1, won: 3, wonValueRial: 150_000_000, lost: 1, goal: GOAL_WON, contacts: 5, replies: 1, replyRate: 50 });
	});
	it('counts the commercial numbers from present stages and recorded activities', () => {
		expect(commercial(PIPE, PIPE_ACTS, PAID)).toEqual({
			qualified: 14,
			// p6 to p13 by stage, p5 and the lost p14 by their recorded reply.
			conversations: 12,
			demosPrepared: 2,
			demosPresented: 1,
			proposals: 7,
			negotiations: 1,
			// Two payments of one business count once; a stage alone counts nothing.
			paying: 2,
			unverified: 3,
			collectedRial: 40_000_000,
			goal: GOAL_WON,
			lost: 3,
			legacy: [
				{ stage: 'demo', count: 1 },
				{ stage: 'won', count: 1 }
			],
			lostReasons: [
				{ reason: 'گران بود', count: 2 },
				{ reason: '', count: 1 }
			]
		});
	});
	it('says unknown, not zero, for what needs activities when they were not read', () => {
		const c = commercial(PIPE, null, null);
		expect(c.conversations).toBeNull();
		expect(c.demosPresented).toBeNull();
		expect(c.paying).toBeNull();
		expect(c.unverified).toBeNull();
		expect(c.collectedRial).toBeNull();
	});
	it('gives verified zeros for a site with no deal', () => {
		expect(commercial([], [], [])).toMatchObject({ qualified: 0, conversations: 0, demosPresented: 0, paying: 0, lost: 0, legacy: [], lostReasons: [] });
	});
	it('has no reply rate when no message was sent', () => {
		expect(totals([], [{ calls: 3, messages: 0, replies: 0, demos: 0 }]).replyRate).toBeNull();
	});
});

const pay = (id: number, opportunity: string, business: string): Payment => ({
	id,
	opportunity,
	business,
	amount_rial: 10_000_000,
	paid_on: '2026-12-20',
	reference: `r${id}`,
	verified_by: 'owner',
	verified_at: '2026-12-20T09:00:00.000Z'
});
// Three payments on two businesses; p10 and p18 hold them, the other customer stages have none.
const PAID = [pay(1, 'p10', 'b1'), pay(2, 'p10', 'b1'), pay(3, 'p18', 'b2'), pay(4, 'p18', 'b2')];

// What the two reads answer for these records: the browser's counting, which
// `sales_numbers_cases.json` holds equal to the server's.
function setup(data: Record<string, unknown[] | Error> = {}, paid: Payment[] = [pay(1, 'o3', 'b1'), pay(2, 'o4', 'b2')]) {
	vi.mocked(mods.modules).mockResolvedValue([
		{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] } as unknown as ModuleInfo
	]);
	const sets: Record<string, unknown[] | Error> = { crm_opportunity: OPPS, crm_activity: ACTIVITIES, ...data };
	vi.mocked(reads.screenRead).mockImplementation((async (name: string) => {
		const set = sets[name === 'crm.sales_numbers' ? 'crm_opportunity' : 'crm_activity'];
		if (set instanceof Error) throw set;
		const deals = sets.crm_opportunity instanceof Error ? [] : (sets.crm_opportunity as typeof OPPS);
		// The server counts activities whatever the person may read.
		const activities = sets.crm_activity instanceof Error ? ACTIVITIES : (sets.crm_activity as typeof ACTIVITIES);
		return served(name, answer({ name, deals, activities, payments: paid, changes: [] }, NOW, TZ));
	}) as never);
}
const refused = () => new Problem({ status: 403, title: 't', detail: 'd' });
const part = (name: string) => screen.getByRole('region', { name });
const rows = (name: string) => within(part(name)).getAllByRole('row').slice(1);
const card = (label: string) => screen.getByText(label).closest('article')!;
vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });

describe('conversion and sources', () => {
	const change = (opportunity: string, to: string) => ({ opportunity, from: null, to, at: '2026-12-20T09:00:00.000Z', actor: 'u', actor_kind: 'human' });

	it('counts only recorded entries, in order, and takes a skip as not passed', () => {
		const got = conversions([
			change('a', 'qualified'), change('a', 'contacted'), change('a', 'responded'),
			// b skips straight to a proposal: it did not pass contact.
			change('b', 'qualified'), change('b', 'proposal'),
			// c was contacted before it was qualified.
			change('c', 'contacted'), change('c', 'qualified')
		]);
		expect(got[0]).toEqual({ from: 'qualified', to: 'contacted', entered: 3, moved: 1 });
		expect(got[1]).toEqual({ from: 'contacted', to: 'responded', entered: 2, moved: 1 });
		expect(got[4]).toEqual({ from: 'proposal', to: 'payment_received', entered: 1, moved: 0 });
		expect(conversions([]).every((c) => c.entered === 0)).toBe(true);
	});

	it('counts stages as they are now, and paying businesses by source', () => {
		const opps = [row('a', { stage: 'proposal', acquisition_source: 'referral' }), row('b', { stage: 'won' }), row('c', { stage: 'nonsense', acquisition_source: 'referral' })];
		expect(atStage(opps)).toMatchObject({ proposal: 1, won: 1, discovered: 1, contacted: 0 });
		expect(bySource(opps, [pay(1, 'a', 'b1'), pay(2, 'a', 'b1')])).toEqual([
			{ source: 'referral', deals: 2, paying: 1 },
			{ source: 'unknown', deals: 1, paying: 0 }
		]);
		expect(bySource(opps, null)[0].paying).toBeNull();
	});

	it('counts one customer for a business with two paid deals, with the money summed', () => {
		const opps = [row('a', { stage: 'payment_received' }), row('b', { stage: 'delivered' })];
		const paid = [pay(1, 'a', 'b1'), pay(2, 'b', 'b1')];
		expect(commercial(opps, [], paid)).toMatchObject({ paying: 1, unverified: 0, collectedRial: 20_000_000 });
		expect(bySource(opps, paid)).toEqual([{ source: 'unknown', deals: 2, paying: 1 }]);
	});

});

describe('sales numbers screen', () => {
	/** As the page's text is compared: every space alike. */
	const plain = (s: string) => s.replace(/\s+/g, ' ').trim();

	beforeEach(() => {
		vi.clearAllMocks();
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(NOW);
		session.currency = 'IRR';
	});

	it('shows the headline numbers, the days and the weeks', async () => {
		setup();
		render(Numbers);
		await screen.findByRole('region', { name: SALES.commercialTitle });
		expect(card(SALES.tileWon)).toHaveTextContent('۳');
		expect(card(SALES.tileOpen)).toHaveTextContent('۲');
		expect(card(SALES.tileContacts(DAYS))).toHaveTextContent('۵');
		expect(card(SALES.tileReplyRate(DAYS))).toHaveTextContent(SALES.percent(50));
		// The site's own money, tenfold smaller than the rial the read gives, with its unit.
		expect(card(SALES.tileWonValue)).toHaveTextContent(/(^|[^۰-۹٬])۱۵٬۰۰۰٬۰۰۰ تومان/);
		expect(rows(SALES.dailyTitle(DAYS))).toHaveLength(DAYS);
		expect(rows(SALES.weeklyTitle(WEEKS))).toHaveLength(WEEKS);
		expect(rows(SALES.colWon)).toHaveLength(WEEKS);
		expect(card(SALES.cPaying)).toHaveTextContent('۲');
		expect(card(SALES.cPaying)).toHaveTextContent(SALES.ofGoal(GOAL_WON));
		expect(card(SALES.paymentUnverified)).toHaveTextContent('۱');
		expect(card(SALES.collected)).toHaveTextContent(/(^|[^۰-۹٬])۲٬۰۰۰٬۰۰۰ تومان/);
		expect(card(SALES.cQualified)).toHaveTextContent('۵');
		expect(card(SALES.cDemosPrepared)).toHaveTextContent('۱');
		expect(within(within(part(SALES.commercialTitle)).getByText(SALES.cLost).closest('article')!).getByText('۱')).toBeInTheDocument();
		expect(within(part(SALES.lostReasonsTitle)).getByText(SALES.noReason)).toBeInTheDocument();
		const today = rows(SALES.dailyTitle(DAYS))[0];
		expect(within(today).getByRole('rowheader')).toHaveTextContent(jalaliDay('2026-12-22'));
		expect([...today.querySelectorAll('td')].map((c) => c.textContent?.trim())).toEqual(['۲', '۱', '۰', '۰']);
	});

	it.each(['EUR', 'IRR'])("writes what was won and collected in the site's currency (%s), and as unknown until it is known", async (currency) => {
		setup();
		session.currency = '';
		render(Numbers);
		await screen.findByRole('region', { name: SALES.commercialTitle });
		for (const label of [SALES.tileWonValue, SALES.collected]) expect(card(label)).toHaveTextContent(KIT_DATA.unknown);
		session.currency = currency;
		await vi.waitFor(() => expect(card(SALES.tileWonValue)).toHaveTextContent(plain(showAmount(150_000_000, currency))));
		expect(card(SALES.collected)).toHaveTextContent(plain(showAmount(20_000_000, currency)));
	});

	it('still shows deal numbers when activities cannot be read, and says so', async () => {
		setup({ crm_activity: new Error('down') });
		render(Numbers);
		await screen.findByRole('region', { name: SALES.commercialTitle });
		expect(card(SALES.tileWon)).toHaveTextContent('۳');
		expect(card(SALES.cConversations)).toHaveTextContent(SALES.unknown);
		expect(card(SALES.cPaying)).toHaveTextContent('۲');
		for (const label of [SALES.tileReplyRate(DAYS), SALES.tileContacts(DAYS), SALES.cDemosPresented]) expect(screen.queryByText(label)).toBeNull();
		expect(screen.getAllByRole('alert')).toHaveLength(1);
	});

	it('shows the deals to a person who may not read activities, with no error', async () => {
		setup({ crm_activity: refused() });
		render(Numbers);
		await screen.findByRole('region', { name: SALES.commercialTitle });
		expect(card(SALES.tileWon)).toHaveTextContent('۳');
		expect(card(SALES.cConversations)).toHaveTextContent(SALES.unknown);
		await vi.waitFor(() => expect(screen.queryByText(SALES.tileContacts(DAYS))).toBeNull());
		expect(screen.queryByRole('region', { name: SALES.dailyTitle(DAYS) })).toBeNull();
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('shows the activities to a person who may not read deals, with no error', async () => {
		setup({ crm_opportunity: refused() });
		render(Numbers);
		await screen.findByRole('region', { name: SALES.dailyTitle(DAYS) });
		expect(card(SALES.tileContacts(DAYS))).toHaveTextContent('۵');
		expect(screen.queryByText(SALES.tileWon)).toBeNull();
		expect(screen.queryByRole('region', { name: SALES.commercialTitle })).toBeNull();
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('shows an error with a retry for the deals and keeps the activities, when the deals read fails', async () => {
		setup({ crm_opportunity: new Error('down') });
		render(Numbers);
		expect(await screen.findByRole('alert')).toBeInTheDocument();
		expect(card(SALES.tileContacts(DAYS))).toHaveTextContent('۵');
		expect(screen.getByRole('region', { name: SALES.dailyTitle(DAYS) })).toBeInTheDocument();
		expect(screen.queryByRole('region', { name: SALES.commercialTitle })).toBeNull();
		setup();
		await fireEvent.click(within(screen.getByRole('alert')).getByRole('button'));
		expect(await screen.findByRole('region', { name: SALES.commercialTitle })).toBeInTheDocument();
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('shows the off note when the CRM is not enabled', async () => {
		vi.mocked(mods.modules).mockResolvedValue([]);
		render(Numbers);
		expect(await screen.findByText(SALES.off)).toBeInTheDocument();
	});
});

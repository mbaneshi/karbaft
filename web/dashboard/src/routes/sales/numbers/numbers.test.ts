import { render, screen, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { SALES } from '$lib/messages/sales';
import type { EntityRow, ModuleInfo } from '$lib/types';
import { DAYS, GOAL_WON, WEEKS, addDays, daily, lastDays, totals, weekStart, weekly } from './logic';
import Numbers from './+page.svelte';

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
	it('has no reply rate when no message was sent', () => {
		expect(totals([], [{ calls: 3, messages: 0, replies: 0, demos: 0 }]).replyRate).toBeNull();
	});
});

const page = (items: unknown[]) => ({ items, next: null, ref_titles: {} });
function setup(data: Record<string, unknown[] | Error> = {}) {
	vi.mocked(mods.modules).mockResolvedValue([
		{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] } as unknown as ModuleInfo
	]);
	const sets: Record<string, unknown[] | Error> = { crm_opportunity: OPPS, crm_activity: ACTIVITIES, ...data };
	vi.mocked(entities.listEntities).mockImplementation((async (t: string) => {
		const v = sets[t] ?? [];
		if (v instanceof Error) throw v;
		return page(v);
	}) as never);
}
const tile = (root: HTMLElement, name: string) => root.querySelector<HTMLElement>(`[data-tile="${name}"]`)!;

describe('sales numbers screen', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(NOW);
	});

	it('shows the headline numbers, the days and the weeks', async () => {
		setup();
		render(Numbers);
		const tiles = await screen.findByTestId('tiles');
		expect(tile(tiles, 'won')).toHaveTextContent(SALES.tileWonOf(3, GOAL_WON));
		expect(tile(tiles, 'open')).toHaveTextContent('۲');
		expect(tile(tiles, 'contacts')).toHaveTextContent('۵');
		expect(tile(tiles, 'reply-rate')).toHaveTextContent(SALES.percent(50));
		expect(tile(tiles, 'won-value')).toHaveTextContent('۱۵٬۰۰۰٬۰۰۰');
		expect(within(screen.getByTestId('daily')).getAllByRole('row')).toHaveLength(DAYS + 1);
		expect(within(screen.getByTestId('weekly')).getAllByRole('row')).toHaveLength(WEEKS + 1);
		const today = screen.getByTestId('daily').querySelector('[data-day="2026-12-22"]')!;
		expect([...today.querySelectorAll('td')].map((c) => c.textContent)).toEqual(['۲', '۱', '۰', '۰']);
	});

	it('still shows deal numbers when activities cannot be read, and says so', async () => {
		setup({ crm_activity: new Error('down') });
		render(Numbers);
		const tiles = await screen.findByTestId('tiles');
		expect(tile(tiles, 'won')).toHaveTextContent(SALES.tileWonOf(3, GOAL_WON));
		expect(tile(tiles, 'reply-rate')).toHaveTextContent(SALES.noMessages);
		expect(screen.getByText(SALES.numbersNoActivities)).toBeInTheDocument();
	});

	it('shows the off note when the CRM is not enabled', async () => {
		vi.mocked(mods.modules).mockResolvedValue([]);
		render(Numbers);
		expect(await screen.findByText(SALES.off)).toBeInTheDocument();
	});
});

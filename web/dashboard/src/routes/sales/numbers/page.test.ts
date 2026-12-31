import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('$lib/api/reads', () => ({ screenRead: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));

import { Problem } from '$lib/api';
import * as mods from '$lib/api/modules';
import * as reads from '$lib/api/reads';
import type { ModuleInfo } from '$lib/types';
import { jalaliDay } from '$lib/jalali';
import { CRM } from '../../crm/messages';
import { SALES } from '../messages';
import { DAYS, WEEKS } from './logic';
import type { ActivityNumbers, DealNumbers } from './reads';
import Page from './+page.svelte';

/**
 * What `numbers.test.ts` leaves open of today's page: its waiting, failed and
 * refused states, its order, and the lists under the figures. Held by what a
 * person sees, so the same tests hold for a page drawn from a document.
 */
const DEALS: DealNumbers = {
	numbers: {
		since: '2026-12-01T08:00:00.000Z', qualified: 7, conversations: 4, demos_prepared: 3, proposals: 2, negotiations: 1, paying: 1,
		unverified: 1, collected_rial: 40_000_000, goal: 10, lost: 3, open: 6, with_demo: 2, won: 2, won_value_rial: 90_000_000
	},
	stages: [{ stage: 'discovered', count: 5 }, { stage: 'demo', count: 1 }, { stage: 'won', count: 0 }],
	legacy: [{ stage: 'demo', count: 1 }],
	lost_reasons: [{ reason: '', count: 1 }, { reason: 'گران بود', count: 2 }],
	conversion: [{ from: 'qualified', to: 'contacted', entered: 4, moved: 3 }, { from: 'meeting', to: 'proposal', entered: 0, moved: 0 }],
	sources: [{ source: 'referral', deals: 4, paying: 1 }],
	weeks: [{ week: '2026-12-12', won: 2 }, { week: '2026-12-19', won: 0 }]
};
const ZERO = { calls: 0, messages: 0, replies: 0, demos: 0 };
const ACTS: ActivityNumbers = {
	activity: { demos_presented: 2, contacts: 9, replies: 1, reply_rate: null },
	days: [{ day: '2026-12-21', ...ZERO, calls: 6 }, { day: '2026-12-22', ...ZERO, calls: 1 }],
	weeks: [{ week: '2026-12-12', ...ZERO, calls: 8 }, { week: '2026-12-19', ...ZERO, calls: 7 }]
};
const field = (values: string[], labels: string[]) => ({ enum: values, 'x-labels': labels });
const crm = (source = true) =>
	[{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {
		stage: field(['discovered', 'qualified', 'contacted', 'meeting', 'proposal', 'demo'], ['شناسایی', 'واجد شرایط', 'تماس', 'جلسه', 'پیشنهاد', 'نمایش']),
		...(source ? { acquisition_source: field(['referral'], ['معرفی']) } : {})
	} } }] }] as unknown as ModuleInfo[];

type Answer = object | Error | 'never';
const answers = (deals: Answer, acts: Answer) =>
	vi.mocked(reads.screenRead).mockImplementation((async (name: string) => {
		const a = name === 'crm.sales_numbers' ? deals : acts;
		if (a === 'never') return new Promise(() => {});
		if (a instanceof Error) throw a;
		return a;
	}) as never);
const refused = () => new Problem({ status: 403, title: 't', detail: 'd' });
const part = (name: string) => screen.getByRole('region', { name });
const lines = (name: string) => within(part(name)).getAllByRole('listitem').map((l) => l.textContent?.replace(/\s+/g, ' ').trim());
const firstCells = (name: string) => within(part(name)).getAllByRole('row').slice(1).map((r) => within(r).getByRole('rowheader').textContent);

beforeEach(() => {
	vi.clearAllMocks();
	vi.mocked(mods.modules).mockResolvedValue(crm());
	answers(DEALS, ACTS);
});

describe('sales numbers page, as it is today', () => {
	it('its parts stand in this order', async () => {
		render(Page);
		await screen.findByRole('region', { name: SALES.commercialTitle });
		expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(SALES.numbersTitle);
		expect(screen.getByText(SALES.numbersIntro)).toBeInTheDocument();
		expect(screen.getAllByRole('heading', { level: 2 }).map((h) => h.textContent)).toEqual([
			SALES.commercialTitle, SALES.nowTitle, SALES.conversionTitle, SALES.sourceTitle, SALES.activityTitle, SALES.dailyTitle(DAYS), SALES.weeklyTitle(WEEKS)
		]);
	});

	it('the button leads back to the desk', async () => {
		render(Page);
		await fireEvent.click(screen.getByRole('button', { name: SALES.backToDesk }));
		expect(goto).toHaveBeenCalledWith(expect.stringMatching(/\/sales$/));
	});

	it('waiting: the head stands, and no number, error or note', async () => {
		answers('never', 'never');
		render(Page);
		await vi.waitFor(() => expect(reads.screenRead).toHaveBeenCalledTimes(2));
		expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(SALES.numbersTitle);
		expect(screen.queryAllByRole('heading', { level: 2 })).toEqual([]);
		expect(screen.queryByRole('alert')).toBeNull();
		expect(screen.queryByText(SALES.off)).toBeNull();
	});

	it('both reads failed: one error, no number; trying again asks both and shows them', async () => {
		answers(new Error('down'), new Error('down'));
		render(Page);
		const alert = await screen.findByRole('alert');
		expect(screen.queryAllByRole('heading', { level: 2 })).toEqual([]);
		answers(DEALS, ACTS);
		await fireEvent.click(within(alert).getByRole('button'));
		expect(await screen.findByRole('region', { name: SALES.commercialTitle })).toBeInTheDocument();
		expect(screen.queryByRole('alert')).toBeNull();
		expect(reads.screenRead).toHaveBeenCalledTimes(4);
	});

	it('both refused: it says so once and shows no number', async () => {
		answers(refused(), refused());
		render(Page);
		expect(await screen.findAllByRole('alert')).toHaveLength(1);
		expect(screen.queryAllByRole('heading', { level: 2 })).toEqual([]);
	});

	it('lost deals: the most frequent reason first, one without a reason named so', async () => {
		render(Page);
		await screen.findByRole('region', { name: SALES.commercialTitle });
		const list = screen.getByRole('list', { name: SALES.lostReasonsTitle });
		expect(within(list).getAllByRole('listitem').map((l) => l.textContent?.trim())).toEqual(['۲ گران بود', `۱ ${SALES.noReason}`]);
	});

	it('nothing lost and nothing in an old stage: a line each, no empty list', async () => {
		answers({ ...DEALS, lost_reasons: [], legacy: [] }, ACTS);
		render(Page);
		expect(await screen.findByText(SALES.noLost)).toBeInTheDocument();
		expect(screen.getByText(SALES.legacyNone)).toBeInTheDocument();
		expect(screen.queryByText(SALES.legacyBasis)).toBeNull();
		expect(screen.queryByRole('list', { name: SALES.lostReasonsTitle })).toBeNull();
	});

	it('stages now: every present stage, an old one only when a deal stands in it, marked', async () => {
		render(Page);
		await screen.findByRole('region', { name: SALES.nowTitle });
		const now = lines(SALES.nowTitle);
		expect(now[0]).toBe('۵ شناسایی');
		expect(now).toContain(`۱ نمایش (${CRM.legacyMark})`);
		expect(now.some((l) => l?.includes('won'))).toBe(false);
	});

	it('conversion: how many of how many, and unknown where nothing entered', async () => {
		render(Page);
		await screen.findByRole('region', { name: SALES.conversionTitle });
		expect(lines(SALES.conversionTitle)).toEqual([`واجد شرایط ← تماس: ${SALES.conversionOf(3, 4)}`, `جلسه ← پیشنهاد: ${SALES.unknown}`]);
	});

	it('sources: by name; the whole part is left out where deals keep no source', async () => {
		const first = render(Page);
		await screen.findByRole('region', { name: SALES.sourceTitle });
		expect(lines(SALES.sourceTitle)).toEqual([`معرفی: ${SALES.sourceLine(4, 1)}`]);
		first.unmount();
		vi.mocked(mods.modules).mockResolvedValue(crm(false));
		render(Page);
		await screen.findByRole('region', { name: SALES.nowTitle });
		expect(screen.queryByRole('region', { name: SALES.sourceTitle })).toBeNull();
	});

	it('days and weeks: the newest first', async () => {
		render(Page);
		await screen.findByRole('region', { name: SALES.dailyTitle(DAYS) });
		expect(firstCells(SALES.dailyTitle(DAYS))).toEqual([jalaliDay('2026-12-22'), jalaliDay('2026-12-21')]);
		expect(firstCells(SALES.weeklyTitle(WEEKS))).toEqual([jalaliDay('2026-12-19'), jalaliDay('2026-12-12')]);
	});

	it('weeks without the deals: who may not read them sees unknown under won, never zero', async () => {
		answers(refused(), ACTS);
		render(Page);
		await screen.findByRole('region', { name: SALES.weeklyTitle(WEEKS) });
		const rows = within(part(SALES.weeklyTitle(WEEKS))).getAllByRole('row').slice(1);
		expect(within(rows[0]).getAllByRole('cell').map((c) => c.textContent)).toEqual(['۷', '۰', '۰', '۰', SALES.unknown]);
	});

	it('no message sent: it says that, not a rate of zero', async () => {
		render(Page);
		expect(await screen.findByText(SALES.noMessages)).toBeInTheDocument();
	});
});

import { paymentOf, tomanEcho } from '../crm/logic';
import { CRM } from '../crm/messages';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { session } from '$lib/session.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn(async () => ({ payments: [] })) }));
import * as commands from '$lib/api/commands';
import { KIT } from '$lib/messages/kit';
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), updateEntity: vi.fn() };
});

import { Problem } from '$lib/api';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import type { EntityRow, ModuleInfo } from '$lib/types';
import { NO_FILTERS, applyEdit, deals, editOf, editValid, missingOwnerOrAction, distinct, dueState, fold, lastActivities, matches, sortDeals, stageCounts, stepChange, stepOff } from './logic';
import { menu } from './menu';
import { SALES } from './messages';
import { MONEY } from '$lib/messages/money';
import { showAmount } from '$lib/money';
import Sales from './+page.svelte';
import opportunitySchema from './opportunity.schema.json';
import { todayList, type Deal } from './logic';

type D = Record<string, unknown>;
const row = (id: string, data: D): EntityRow => ({ id, version: 1, data });
const TZ = 'Asia/Tehran';
const NOW = new Date('2026-12-22T09:00:00Z');

const BUSINESSES = [
	row('b1', { name: 'کلینیک نمونهٔ یک', category: 'دندانپزشکی', city: 'شیراز', phone: '07130000001' }),
	row('b2', { name: 'کلینیک نمونهٔ دو', category: 'دندانپزشکی', city: 'مرودشت', phone: '07130000002', do_not_contact: true }),
	row('b3', { name: 'فروشگاه نمونه', category: 'فروشگاه', city: 'شیراز', phone: '' })
];
const OPPS = [
	row('o1', { business: 'b1', title: 'سایت و نوبت‌دهی', stage: 'contacted', next_follow_up: '2026-12-20T08:00:00Z', estimated_value_rial: 50_000_000 }),
	row('o2', { business: 'b2', title: 'سایت', stage: 'meeting', next_follow_up: '2026-12-22T10:00:00Z', demo_url: 'https://demo.example', stale: true }),
	row('o3', { business: 'b3', title: 'فروشگاه اینترنتی', stage: 'payment_received', next_follow_up: '2026-12-01T08:00:00Z', won_value_rial: 90_000_000, estimated_value_rial: 1 }),
	row('o4', { business: 'gone', title: 'بدون کسب‌وکار', stage: 'nonsense' })
];
const ACTIVITIES = [
	row('a1', { opportunity: 'o1', kind: 'call', occurred_at: '2026-12-18T08:00:00Z' }),
	row('a2', { opportunity: 'o1', kind: 'message', occurred_at: '2026-12-19T08:00:00Z' }),
	row('a3', { opportunity: 'o2', kind: 'demo', occurred_at: '2026-12-21T08:00:00Z' }),
	row('a4', { kind: 'note', occurred_at: '2026-12-21T08:00:00Z' })
];
const all = () => deals(OPPS, BUSINESSES, ACTIVITIES, NOW, TZ);
const byId = (id: string) => all().find((d) => d.id === id)!;

// These screens count in rial; the shell sets the currency once `/v1/site/info` has answered.
beforeEach(() => {
	session.currency = 'IRR';
});

describe('sales desk logic', () => {
	it('joins a deal with its business and its newest activity', () => {
		expect(byId('o1')).toMatchObject({
			business: 'کلینیک نمونهٔ یک',
			city: 'شیراز',
			phone: '07130000001',
			stage: 'contacted',
			last: { kind: 'message', at: '2026-12-19T08:00:00Z' },
			hasDemo: false,
			valueRial: 50_000_000
		});
		expect(lastActivities(ACTIVITIES).size).toBe(2);
	});
	it('keeps a deal whose business is missing and counts an unknown stage as discovered', () => {
		expect(byId('o4')).toMatchObject({ business: '', title: 'بدون کسب‌وکار', stage: 'discovered', last: null, valueRial: null });
	});
	it('marks overdue and today only on open deals', () => {
		expect(byId('o1').due).toBe('overdue');
		expect(byId('o2').due).toBe('today');
		expect(byId('o3').due).toBeNull();
		expect(dueState('not a date', 'meeting', NOW, TZ)).toBeNull();
		expect(dueState('2026-12-23T08:00:00Z', 'meeting', NOW, TZ)).toBeNull();
	});
	it('shows the contract value once won, the estimate before', () => {
		expect(byId('o3').valueRial).toBe(90_000_000);
	});
	it('carries do-not-contact, demo and stale flags', () => {
		expect(byId('o2')).toMatchObject({ doNotContact: true, hasDemo: true, stale: true });
	});
	it('sorts overdue first, then today, then by stage', () => {
		expect(sortDeals(all()).map((d) => d.id)).toEqual(['o1', 'o2', 'o4', 'o3']);
	});
	it('counts per stage and lists cities and categories', () => {
		expect(stageCounts(all())).toMatchObject({ discovered: 1, contacted: 1, meeting: 1, payment_received: 1, lost: 0 });
		expect(distinct(all(), 'city')).toEqual(['شیراز', 'مرودشت']);
		expect(distinct(all(), 'category')).toHaveLength(2);
	});
	it('filters by stage, city, category and due', () => {
		const ids = (f: Partial<typeof NO_FILTERS>) => all().filter((d) => matches(d, { ...NO_FILTERS, ...f })).map((d) => d.id);
		expect(ids({ stage: 'meeting' })).toEqual(['o2']);
		expect(ids({ city: 'شیراز' })).toEqual(['o1', 'o3']);
		expect(ids({ category: 'فروشگاه' })).toEqual(['o3']);
		expect(ids({ dueOnly: true })).toEqual(['o1', 'o2']);
		expect(ids({})).toHaveLength(4);
	});
	it('searches name, title, city and phone, with Arabic letters and Persian digits folded', () => {
		const ids = (query: string) => all().filter((d) => matches(d, { ...NO_FILTERS, query })).map((d) => d.id);
		expect(ids('كلينيك')).toEqual(['o1', 'o2']);
		expect(ids('نوبت')).toEqual(['o1']);
		expect(ids('مرودشت')).toEqual(['o2']);
		expect(ids('۰۰۰۲')).toEqual(['o2']);
		expect(ids('هیچ')).toEqual([]);
		expect(fold(' ي ك ۱٢ ')).toBe('ی ک 12');
	});
	it('starts the row dialog from the deal: stage, follow-up day in the site timezone, reason', () => {
		expect(editOf(byId('o1'), TZ)).toEqual({ stage: 'contacted', day: '2026-12-20', lostReason: '', owner: '', nextAction: '', source: 'unknown' });
		expect(editOf(byId('o4'), TZ)).toEqual({ stage: 'discovered', day: null, lostReason: '', owner: '', nextAction: '', source: 'unknown' });
	});
	it('writes nothing when the edit changes nothing', () => {
		expect(applyEdit(byId('o1'), editOf(byId('o1'), TZ), TZ)).toBeNull();
	});
	it('changes the stage and keeps every other field and the follow-up hour', () => {
		const d = byId('o1');
		const data = applyEdit(d, { ...editOf(d, TZ), stage: 'meeting' }, TZ);
		expect(data).toEqual({ ...d.row.data, stage: 'meeting', lost_reason: '' });
		expect(data?.next_follow_up).toBe('2026-12-20T08:00:00Z');
	});
	it('sets a new follow-up day at 09:00 in the site timezone, and clears it', () => {
		const d = byId('o1');
		expect(applyEdit(d, { ...editOf(d, TZ), day: '2026-12-25' }, TZ)?.next_follow_up).toBe('2026-12-25T05:30:00.000Z');
		expect(applyEdit(d, { ...editOf(d, TZ), day: null }, TZ)?.next_follow_up).toBeNull();
	});
	it('needs a reason for a lost deal and stores it trimmed', () => {
		const d = byId('o1');
		expect(editValid({ stage: 'lost', day: null, lostReason: '  ', owner: '', nextAction: '', source: 'unknown' })).toBe(false);
		expect(editValid({ stage: 'meeting', day: null, lostReason: '', owner: '', nextAction: '', source: 'unknown' })).toBe(true);
		expect(applyEdit(d, { ...editOf(d, TZ), stage: 'lost', lostReason: ' گران بود ' }, TZ)).toMatchObject({ stage: 'lost', lost_reason: 'گران بود' });
	});
	it('writes owner and next action only when they change, trimmed', () => {
		const d = byId('o1');
		const data = applyEdit(d, { ...editOf(d, TZ), owner: ' mehdi ', nextAction: ' تماس برای جلسه ' }, TZ);
		expect(data).toEqual({ ...d.row.data, lost_reason: '', owner: 'mehdi', next_action: 'تماس برای جلسه' });
		expect(Object.keys(applyEdit(d, { ...editOf(d, TZ), stage: 'meeting' }, TZ) ?? {})).not.toContain('owner');
	});
	it('flags a worked deal with no owner or no next action, and nothing else', () => {
		const deal = (stage: string, extra: D = {}) => deals([row('x', { title: 't', stage, ...extra })], [], [], NOW, TZ)[0];
		expect(missingOwnerOrAction(deal('qualified'))).toBe(true);
		expect(missingOwnerOrAction(deal('negotiation', { owner: 'mehdi' }))).toBe(true);
		expect(missingOwnerOrAction(deal('negotiation', { owner: 'mehdi', next_action: 'تماس' }))).toBe(false);
		expect(missingOwnerOrAction(deal('discovered'))).toBe(false);
		expect(missingOwnerOrAction(deal('lost'))).toBe(false);
		expect(missingOwnerOrAction(deal('active'))).toBe(false);
	});
	it('is in the menu only with the deal type, after the queue', () => {
		const ctx = (types: string[]) => ({
			groups: [],
			perms: [],
			entities: types.map((type) => ({ kind: 'record' as const, type, version: 1, label: '', hint: '', description: '', label_plural: '', title_field: '', schema: {} }))
		});
		const items = typeof menu === 'function' ? menu(ctx(['crm_opportunity'])) : [];
		expect(items.map((i) => [i.label, i.href, i.order])).toEqual([[SALES.menu, '/sales', 23]]);
		expect(typeof menu === 'function' && menu(ctx(['page']))).toEqual([]);
	});
});

/** Open the kit select labelled `label` inside `root` and choose the option named `option`. */
async function choose(root: HTMLElement, label: string, option: string) {
	const trigger = within(root).getByLabelText(label);
	trigger.focus();
	await fireEvent.keyDown(trigger, { key: 'ArrowDown' });
	const item = await screen.findByRole('option', { name: option });
	await fireEvent.pointerMove(item);
	await fireEvent.pointerUp(item);
	await fireEvent.click(item);
}

const page = (items: unknown[]) => ({ items, next: null, ref_titles: {} });
const STAGE_ENUM = ['discovered', 'qualified', 'contacted', 'responded', 'meeting', 'proposal', 'payment_received', 'lost', 'onboarding'];
const STAGE_LABELS = ['پیدا شده', 'مناسب است', 'تماس گرفتیم', 'پاسخ گرفتیم', 'جلسه', 'پیشنهاد قیمت', 'پرداخت گرفتیم', 'از دست رفت', 'راه‌اندازی'];

function setup(data: Record<string, unknown[] | Error> = {}, extraProps: Record<string, unknown> = {}) {
	vi.mocked(mods.modules).mockResolvedValue([
		{
			id: 'crm',
			enabled: true,
			entities: [
				{ type: 'crm_opportunity', schema: { properties: { stage: { enum: STAGE_ENUM, 'x-labels': STAGE_LABELS }, ...extraProps } } },
				{ type: 'crm_activity', schema: { properties: { kind: { enum: ['call', 'message', 'demo'], 'x-labels': ['تماس تلفنی', 'پیام', 'نمایش محصول'] } } } }
			]
		} as unknown as ModuleInfo
	]);
	const sets: Record<string, unknown[] | Error> = { crm_opportunity: OPPS, crm_business: BUSINESSES, crm_activity: ACTIVITIES, ...data };
	vi.mocked(entities.listEntities).mockImplementation((async (t: string) => {
		const v = sets[t] ?? [];
		if (v instanceof Error) throw v;
		return page(v);
	}) as never);
}

describe('sales desk screen', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(NOW);
	});

	it('opens the deal from the list of the day', async () => {
		setup();
		render(Sales);
		const list = await screen.findByTestId('today');
		await fireEvent.click(within(list).getAllByRole('button', { name: new RegExp(SALES.todayOpen) })[0]);
		expect(await screen.findByRole('dialog')).toBeInTheDocument();
	});

	it('shows every deal in one table with its stage, city, phone and last activity', async () => {
		setup();
		render(Sales);
		const table = await screen.findByTestId('deals');
		const rows = within(table).getAllByTestId('deal');
		expect(rows).toHaveLength(4);
		const first = within(rows[0]);
		expect(first.getByText('کلینیک نمونهٔ یک')).toBeInTheDocument();
		expect(first.getByText(/· شیراز$/)).toBeInTheDocument();
		expect(first.getByText('07130000001')).toBeInTheDocument();
		expect(first.getByText('تماس گرفتیم')).toBeInTheDocument();
		expect(first.getByText(SALES.overdue)).toBeInTheDocument();
		expect(first.getByText('پیام')).toBeInTheDocument();
		expect(screen.getByTestId('shown')).toHaveTextContent(SALES.shown(4, 4));
	});

	const phoneWidth = () => vi.stubGlobal('matchMedia', () => ({ matches: true, addEventListener: () => {}, removeEventListener: () => {} }));
	/** `n` contacted deals, listed in the order of their names. */
	const many = (n: number) => Array.from({ length: n }, (_, i) => row(`m${i}`, { title: `فرصت ${String(i + 10)}`, stage: 'contacted' }));

	it('gives a phone a card per deal, ten at a time', async () => {
		phoneWidth();
		setup({ crm_opportunity: many(12) });
		render(Sales);
		const cards = await screen.findByTestId('deals');
		expect(screen.queryByRole('table')).toBeNull();
		expect(within(cards).getAllByTestId('deal')).toHaveLength(10);
		expect(screen.getByTestId('shown')).toHaveTextContent(SALES.onScreen(10));
		expect(within(cards).getByRole('button', { name: SALES.whyFor('فرصت 10') })).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: SALES.moreRows(2, 2) }));
		expect(within(cards).getAllByTestId('deal')).toHaveLength(12);
		// The button is gone: the focus is on the first new card, and the press is announced.
		await waitFor(() => expect(document.activeElement).toHaveTextContent('فرصت 20'));
		expect(screen.getByTestId('more-said')).toHaveTextContent(SALES.moreShown(2, 12, 12));
		vi.unstubAllGlobals();
	});

	it('keeps the edited card on a phone when the new order moves it past the first ten', async () => {
		phoneWidth();
		const opps = many(12);
		setup({ crm_opportunity: opps });
		vi.mocked(entities.updateEntity).mockResolvedValue({ version: 2 } as never);
		render(Sales);
		const cards = await screen.findByTestId('deals');
		await fireEvent.click(within(cards).getByRole('button', { name: SALES.whyFor('فرصت 10') }));
		const dialog = await screen.findByRole('dialog');
		await choose(dialog, SALES.stage, 'جلسه');
		setup({ crm_opportunity: [{ ...opps[0], version: 2, data: { ...opps[0].data, stage: 'meeting' } }, ...opps.slice(1)] });
		await fireEvent.click(within(dialog).getByRole('button', { name: SALES.save }));
		await waitFor(() => expect(within(screen.getByTestId('deals')).getAllByTestId('deal')).toHaveLength(12));
		expect(within(screen.getByTestId('deals')).getAllByTestId('deal')[11]).toHaveTextContent('فرصت 10');
		vi.unstubAllGlobals();
	});

	it('hides the phone of a business marked do-not-contact', async () => {
		setup();
		render(Sales);
		const rows = within(await screen.findByTestId('deals')).getAllByTestId('deal');
		expect(within(rows[1]).getByText(SALES.noContact)).toBeInTheDocument();
		expect(within(rows[1]).queryByText('07130000002')).toBeNull();
	});

	it('filters by a stage chip and clears again', async () => {
		setup();
		render(Sales);
		const chips = await screen.findByTestId('stage-chips');
		const meeting = within(chips).getByRole('button', { name: /^جلسه/ });
		const every = within(chips).getByRole('button', { name: new RegExp(`^${SALES.all}`) });
		await fireEvent.click(meeting);
		expect(meeting).toHaveAttribute('aria-pressed', 'true');
		// Releasing it goes back to all, which stays pressed however often it is pressed.
		await fireEvent.click(meeting);
		expect(every).toHaveAttribute('aria-pressed', 'true');
		await fireEvent.click(every);
		expect(every).toHaveAttribute('aria-pressed', 'true');
		await fireEvent.click(meeting);
		expect(within(screen.getByTestId('deals')).getAllByTestId('deal')).toHaveLength(1);
		expect(screen.getByTestId('shown')).toHaveTextContent(SALES.shown(1, 4));
		await fireEvent.click(screen.getByRole('button', { name: SALES.clear }));
		expect(within(screen.getByTestId('deals')).getAllByTestId('deal')).toHaveLength(4);
	});

	it('searches as the seller types and says so when nothing matches', async () => {
		setup();
		render(Sales);
		const box = await screen.findByLabelText(SALES.search);
		await fireEvent.input(box, { target: { value: 'مرودشت' } });
		expect(within(screen.getByTestId('deals')).getAllByTestId('deal')).toHaveLength(1);
		await fireEvent.input(box, { target: { value: 'چیزی که نیست' } });
		expect(screen.getByText(SALES.noMatch)).toBeInTheDocument();
		expect(screen.queryByTestId('deals')).toBeNull();
	});

	it('changes a stage from the row with one update, then reloads', async () => {
		setup();
		vi.mocked(entities.updateEntity).mockResolvedValue({ version: 2 } as never);
		render(Sales);
		const rows = within(await screen.findByTestId('deals')).getAllByTestId('deal');
		await fireEvent.click(within(rows[0]).getByRole('button', { name: SALES.edit }));
		const dialog = await screen.findByRole('dialog');
		await choose(dialog, SALES.stage, 'جلسه');
		await fireEvent.click(within(dialog).getByRole('button', { name: SALES.save }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledTimes(1));
		expect(entities.updateEntity).toHaveBeenCalledWith('crm_opportunity', 'o1', { ...OPPS[0].data, stage: 'meeting', lost_reason: '' }, 1);
		await waitFor(() => expect(vi.mocked(entities.listEntities).mock.calls.filter((c) => c[0] === 'crm_opportunity')).toHaveLength(2));
	});

	it('will not save a lost deal without its reason', async () => {
		setup();
		render(Sales);
		const rows = within(await screen.findByTestId('deals')).getAllByTestId('deal');
		await fireEvent.click(within(rows[0]).getByRole('button', { name: SALES.edit }));
		const dialog = await screen.findByRole('dialog');
		await choose(dialog, SALES.stage, 'از دست رفت');
		expect(within(dialog).getByRole('button', { name: SALES.save })).toBeDisabled();
		await fireEvent.input(within(dialog).getByLabelText(SALES.lostReason, { exact: false }), { target: { value: 'گران بود' } });
		expect(within(dialog).getByRole('button', { name: SALES.save })).toBeEnabled();
		expect(entities.updateEntity).not.toHaveBeenCalled();
	});

	it('shows owner and next action, and edits them, only when the site has the two fields', async () => {
		setup();
		const first = render(Sales);
		await screen.findByTestId('deals');
		expect(screen.queryByTestId('owner-cell')).toBeNull();
		first.unmount();

		setup({ crm_opportunity: [{ ...OPPS[0], data: { ...OPPS[0].data, owner: 'mehdi' } }, OPPS[1]] }, { owner: { type: 'string' }, next_action: { type: 'string' } });
		vi.mocked(entities.updateEntity).mockResolvedValue({ version: 2 } as never);
		render(Sales);
		const rows = within(await screen.findByTestId('deals')).getAllByTestId('deal');
		expect(within(rows[0]).getByTestId('owner-cell')).toHaveTextContent('mehdi');
		expect(within(rows[0]).getByText(SALES.noNextAction)).toBeInTheDocument();
		await fireEvent.click(within(rows[0]).getByRole('button', { name: SALES.edit }));
		const dialog = await screen.findByRole('dialog');
		await fireEvent.input(within(dialog).getByLabelText(SALES.nextAction, { exact: false }), { target: { value: 'تماس برای جلسه' } });
		await fireEvent.click(within(dialog).getByRole('button', { name: SALES.save }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledTimes(1));
		expect(vi.mocked(entities.updateEntity).mock.calls[0][2]).toMatchObject({ owner: 'mehdi', next_action: 'تماس برای جلسه', stage: 'contacted' });
	});

	// A deal's value is minor units of the site's currency. This desk wrote toman whatever the site: 1.5 million
	// cents, 15,000.00 euro, read «۱۵۰٬۰۰۰ تومان».
	it.each(['EUR', 'IRR'])("writes a deal's value in the site's currency (%s), and as unknown until it is known", async (currency) => {
		setup();
		session.currency = '';
		render(Sales);
		const list = await screen.findByTestId('deals');
		const valued = OPPS.map((o) => (o.data as { estimated_value_rial?: number }).estimated_value_rial).filter((v): v is number => typeof v === 'number');
		expect(valued.length).toBeGreaterThan(0);
		expect(list.textContent).toContain(MONEY.unknown);
		expect(list.textContent).not.toMatch(/تومان|ریال/);
		session.currency = currency;
		await waitFor(() => expect(list.textContent).not.toContain(MONEY.unknown));
		expect(valued.some((v) => list.textContent!.includes(showAmount(v, currency)))).toBe(true);
		expect(/تومان/.test(list.textContent!)).toBe(currency === 'IRR');
	});

	it('offers neither an offer nor a payment on a site that is not rial, and says why', async () => {
		setup();
		session.currency = 'EUR';
		render(Sales);
		const rows = within(await screen.findByTestId('deals')).getAllByTestId('deal');
		await fireEvent.click(within(rows[0]).getByRole('button', { name: SALES.edit }));
		const dialog = await screen.findByRole('dialog');
		await choose(dialog, SALES.stage, 'راه‌اندازی');
		expect(within(dialog).queryByTestId('payment')).toBeNull();
		expect(within(dialog).getByRole('status')).toHaveTextContent(MONEY.closed);
		session.currency = 'IRR';
	});

	it('takes payment evidence at a customer stage: the edit first, then the record', async () => {
		setup();
		vi.mocked(entities.updateEntity).mockResolvedValue({ version: 2 } as never);
		vi.mocked(commands.runCommand).mockImplementation((async (name: string) => (name === 'crm.payments' ? { payments: [] } : { recorded: true })) as never);
		render(Sales);
		const rows = within(await screen.findByTestId('deals')).getAllByTestId('deal');
		await fireEvent.click(within(rows[0]).getByRole('button', { name: SALES.edit }));
		const dialog = await screen.findByRole('dialog');
		expect(within(dialog).queryByTestId('payment')).toBeNull();
		await choose(dialog, SALES.stage, 'راه‌اندازی');
		const box = within(dialog).getByTestId('payment');
		await fireEvent.input(within(box).getByLabelText(CRM.closeDealAmount, { exact: false }), { target: { value: '۵۰۰' } });
		// Half an entry: the button says what it would do, and cannot yet.
		expect(within(dialog).getByRole('button', { name: CRM.closeDealSubmit })).toBeDisabled();
		expect(within(box).getByText(CRM.paymentIncomplete)).toBeInTheDocument();
		expect(box.querySelector('[aria-live="polite"]')).toHaveTextContent(CRM.paymentEcho('۵۰۰'));
		await fireEvent.click(within(box).getByLabelText(CRM.paymentDay));
		await fireEvent.click(await screen.findByRole('button', { name: KIT.today }));
		await fireEvent.input(within(box).getByLabelText(CRM.paymentReference, { exact: false }), { target: { value: 'trk-1' } });
		await fireEvent.click(within(dialog).getByRole('button', { name: CRM.closeDealSubmit }));
		await waitFor(() => expect(commands.runCommand).toHaveBeenCalledWith('crm.payment.record', { opportunity: 'o1', amount_rial: 5000, paid_on: expect.any(String), reference: 'trk-1' }));
		expect(vi.mocked(entities.updateEntity).mock.calls[0][2]).toMatchObject({ stage: 'onboarding' });
	});

	it('still shows the deals when activities cannot be read, and says what is missing', async () => {
		setup({ crm_activity: new Problem({ status: 403, title: 'forbidden', detail: '' }) });
		render(Sales);
		expect(within(await screen.findByTestId('deals')).getAllByTestId('deal')).toHaveLength(4);
		expect(screen.getByText(SALES.activitiesFailed)).toBeInTheDocument();
	});

	it('shows the empty state, the off note and a failure with retry', async () => {
		setup({ crm_opportunity: [] });
		const empty = render(Sales);
		expect(await screen.findByText(SALES.empty)).toBeInTheDocument();
		empty.unmount();

		vi.mocked(mods.modules).mockResolvedValue([]);
		const offView = render(Sales);
		expect(await screen.findByText(SALES.off)).toBeInTheDocument();
		offView.unmount();

		setup({ crm_opportunity: new Error('down') });
		render(Sales);
		await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
		expect(screen.queryByTestId('deals')).toBeNull();
	});
});

describe('payment evidence on a sales row', () => {
	const paid = { id: 7, opportunity: 'o1', business: 'b1', amount_rial: 25_000_000, paid_on: '2026-12-20', reference: 'trk-9', verified_by: 'owner', verified_at: '2026-12-20T09:00:00.000Z' };

	it('marks a customer-stage deal with no payment as not verified, and only that one', () => {
		const opps = [row('x', { title: 't', stage: 'payment_received' }), row('o1', { title: 't', stage: 'onboarding' }), row('y', { title: 't', stage: 'proposal' })];
		const list = deals(opps, [], [], NOW, TZ, [paid]);
		expect(list.map((d) => d.unverified)).toEqual([true, false, false]);
		// Unreadable payments say nothing either way.
		expect(deals(opps, [], [], NOW, TZ, null).map((d) => d.unverified)).toEqual([false, false, false]);
	});

	it('takes evidence whole or not at all', () => {
		expect(paymentOf('', null, ' ')).toBe('empty');
		expect(paymentOf('۱۰۰', null, 'r')).toBe('partial');
		expect(tomanEcho('۲۵۰۰۰۰')).toBe('250٬000');
		expect(tomanEcho('x')).toBe('');
		expect(paymentOf('۰', '2026-12-20', 'r')).toBe('partial');
		expect(paymentOf('۱۰۰', '2026-12-20', ' r ')).toEqual({ amount_rial: 1000, paid_on: '2026-12-20', reference: 'r' });
	});
});

describe('why and what next', () => {
	it('works out what is missing and stores nothing', () => {
		const contacts = [row('c1', { business: 'b1', name: 'نمونه' })];
		const list = deals(OPPS, BUSINESSES, ACTIVITIES, NOW, TZ, null, contacts);
		expect(list.find((d) => d.id === 'o1')!.missing).toEqual(['website', 'address']);
		expect(list.find((d) => d.id === 'o3')!.missing).toEqual(['phone', 'website', 'address', 'person']);
		// Contacts unread: a person's name is not called missing.
		expect(byId('o1').missing).toEqual(['website', 'address']);
		// A deal whose business could not be read says nothing is known to lack.
		expect(byId('o4').missing).toEqual([]);
	});
	it('says why «send the offer» can no longer be done', () => {
		expect(stepOff('send_offer', 'ready')).toBe('');
		expect(stepOff('send_offer', undefined)).toBe('');
		expect(stepOff('follow_up', 'withdrawn')).toBe('');
		expect(stepOff('send_offer', 'withdrawn')).toBe('withdrawn');
		expect(stepOff('send_offer', 'expired')).toBe('expired');
		expect(stepOff('send_offer', null)).toBe('none');
	});

	it('sends a step only when it changed, with a reason only for not suitable', () => {
		expect(stepChange(byId('o1'), 'none', 'x')).toBeNull();
		expect(stepChange(byId('o1'), 'look_at_site', 'x')).toEqual({ step: 'look_at_site', reason: '' });
		expect(stepChange(byId('o1'), 'not_suitable', ' بسته ')).toEqual({ step: 'not_suitable', reason: 'بسته' });
	});
	it('shows the block in the dialog and asks a reason before saving "not suitable"', async () => {
		setup({}, { next_step: { enum: ['none', 'not_suitable'], 'x-labels': ['انتخاب نشده', 'مناسب نیست'] } });
		vi.mocked(commands.runCommand).mockImplementation((async (name: string) => (name === 'crm.payments' ? { payments: [] } : { step: 'not_suitable' })) as never);
		render(Sales);
		const rows = within(await screen.findByTestId('deals')).getAllByTestId('deal');
		await fireEvent.click(within(rows[0]).getByRole('button', { name: SALES.edit }));
		const why = await screen.findByTestId('why');
		expect(why).toHaveTextContent(SALES.missing.website);
		await fireEvent.pointerDown(within(why).getByLabelText(SALES.nextStep), { button: 0, pointerType: 'mouse' });
		await fireEvent.pointerUp(await screen.findByRole('option', { name: 'مناسب نیست' }), { button: 0, pointerType: 'mouse' });
		const save = screen.getByRole('button', { name: SALES.save });
		expect(save).toBeDisabled();
		await fireEvent.input(screen.getByLabelText(SALES.stepReason, { exact: false }), { target: { value: 'تعطیل' } });
		await fireEvent.click(save);
		await waitFor(() => expect(commands.runCommand).toHaveBeenCalledWith('crm.next_step.set', { opportunity: 'o1', step: 'not_suitable', reason: 'تعطیل' }));
		expect(entities.updateEntity).not.toHaveBeenCalled();
	});
});

describe('first contact', () => {
	const STEPS = { next_step: { enum: ['none', 'look_at_site'], 'x-labels': ['انتخاب نشده', 'دیدن سایت'] } };
	const chosen = [{ ...OPPS[0], data: { ...OPPS[0].data, next_step: 'look_at_site' } }];
	const answer = (prepare: unknown) =>
		vi.mocked(commands.runCommand).mockImplementation((async (name: string) =>
			name === 'crm.payments' ? { payments: [] } : name === 'crm.first_contact.prepare' ? prepare : { next_follow_up: 'x' }) as never);
	const openDeal = async () => {
		render(Sales);
		const rows = within(await screen.findByTestId('deals')).getAllByTestId('deal');
		await fireEvent.click(within(rows[0]).getByRole('button', { name: SALES.edit }));
		return screen.findByRole('dialog');
	};

	it('shows the prepared text, and records the edited words as sent by hand', async () => {
		setup({ crm_opportunity: chosen }, STEPS);
		answer({ text: 'سلام نمونه' });
		await openDeal();
		const box = await screen.findByTestId('first-contact');
		await fireEvent.input(within(box).getByLabelText(SALES.firstText, { exact: false }), { target: { value: 'متن خودم' } });
		await fireEvent.click(within(box).getByRole('button', { name: SALES.iSent }));
		await waitFor(() =>
			expect(commands.runCommand).toHaveBeenCalledWith('crm.first_contact.sent', {
				opportunity: 'o1',
				way: 'phone',
				text: 'متن خودم',
				follow_up: expect.stringMatching(/T05:30:00/)
			})
		);
		expect(entities.updateEntity).not.toHaveBeenCalled();
	});

	it('has no box for a business the server refuses', async () => {
		setup({ crm_opportunity: chosen }, STEPS);
		answer({ refused: 'do_not_contact' });
		await openDeal();
		await waitFor(() => expect(commands.runCommand).toHaveBeenCalledWith('crm.first_contact.prepare', { opportunity: 'o1' }));
		expect(screen.queryByTestId('first-contact')).toBeNull();
	});

	it('offers starter texts when the trade has none, then shows the text', async () => {
		setup({ crm_opportunity: chosen }, STEPS);
		let added = false;
		vi.mocked(commands.runCommand).mockImplementation((async (name: string) => {
			if (name === 'crm.payments') return { payments: [] };
			if (name === 'crm.first_contact.starters') return ((added = true), { added: 9 });
			return added ? { text: '[نام شما] هستم' } : { refused: 'no_text' };
		}) as never);
		await openDeal();
		await fireEvent.click(await screen.findByRole('button', { name: SALES.addTexts }));
		const box = await screen.findByTestId('first-contact');
		// Nothing goes out without the sender's name.
		expect(within(box).getByRole('button', { name: SALES.iSent })).toBeDisabled();
		expect(within(box).getByRole('button', { name: SALES.copy })).toBeDisabled();
		await fireEvent.input(within(box).getByLabelText(SALES.firstText, { exact: false }), { target: { value: 'سارا هستم' } });
		expect(within(box).getByRole('button', { name: SALES.iSent })).toBeEnabled();
	});

	it('shows a trade the finder knows in Persian and any other as written', async () => {
		setup({ crm_business: [row('b1', { name: 'الف', category: 'dental clinic', city: 'شیراز' }), row('b3', { name: 'ج', category: 'گل‌فروشی', city: 'شیراز' })] });
		render(Sales);
		const table = await screen.findByTestId('deals');
		expect(within(table).getAllByText(/^دندان‌پزشکی/).length).toBeGreaterThan(0);
		expect(within(table).getAllByText(/^گل‌فروشی/).length).toBeGreaterThan(0);
		expect(within(table).queryByText('dental clinic')).toBeNull();
	});

	it('offers the next steps from the schema the server really sends', async () => {
		setup({}, opportunitySchema.properties);
		answer({ text: 'x' });
		const dialog = await openDeal();
		await fireEvent.pointerDown(within(dialog).getByLabelText(SALES.nextStep), { button: 0, pointerType: 'mouse' });
		const { enum: values, 'x-labels': labels } = opportunitySchema.properties.next_step;
		// This deal has no ready offer, so "send the offer" is not among them.
		const sends = values.indexOf('send_offer');
		for (const name of labels.filter((_, i) => i !== sends)) expect(await screen.findByRole('option', { name })).toBeInTheDocument();
		expect(screen.queryByRole('option', { name: labels[sends] })).toBeNull();
	});

	it('offers "send the offer" once the deal has a ready one', async () => {
		setup({}, opportunitySchema.properties);
		vi.mocked(commands.runCommand).mockImplementation((async (name: string) =>
			name === 'crm.offer.list' ? { offers: [{ id: 1, state: 'ready', path: '/proposal/abc', valid_until: '2027-01-06' }] } : {}) as never);
		const dialog = await openDeal();
		await screen.findByText(`${location.origin}/proposal/abc`);
		await fireEvent.pointerDown(within(dialog).getByLabelText(SALES.nextStep), { button: 0, pointerType: 'mouse' });
		const { enum: values, 'x-labels': labels } = opportunitySchema.properties.next_step;
		expect(await screen.findByRole('option', { name: labels[values.indexOf('send_offer')] })).toBeInTheDocument();
	});

	it('asks for nothing before a next step is chosen', async () => {
		setup({}, STEPS);
		answer({ text: 'x' });
		await openDeal();
		expect(screen.queryByTestId('first-contact')).toBeNull();
		expect(commands.runCommand).not.toHaveBeenCalledWith('crm.first_contact.prepare', expect.anything());
	});
});

describe('today list', () => {
	const deal = (id: string, over: Partial<Deal> = {}) =>
		({ id, businessId: `b-${id}`, category: 'salon', stage: 'discovered', followUp: '', due: null, contact: null, step: 'none', score: 50, doNotContact: false, rejected: false, ...over }) as Deal;
	const ids = (list: Deal[], limit?: number) => todayList(list, limit).map((t) => t.deal.id);

	it('puts due follow-ups first, then answers, then new ones', () => {
		const list = [
			deal('new'),
			deal('answered', { stage: 'responded', contact: 'reply' }),
			deal('today', { stage: 'contacted', contact: 'call', due: 'today', followUp: '2026-12-22T05:30:00Z' }),
			deal('late', { stage: 'contacted', contact: 'call', due: 'overdue', followUp: '2026-12-01T05:30:00Z' })
		];
		expect(todayList(list).map((t) => [t.deal.id, t.why])).toEqual([['late', 'due'], ['today', 'due'], ['answered', 'answered'], ['new', 'new']]);
	});

	it('takes the trades in turn, the higher score first, and stops at the limit', () => {
		const list = [deal('s1', { score: 90 }), deal('s2', { score: 80 }), deal('s3', { score: 70 }), deal('r1', { category: 'restaurant', score: 40 }), deal('r2', { category: 'restaurant', score: 30 })];
		expect(ids(list, 4)).toEqual(['s1', 'r1', 's2', 'r2']);
		expect(ids(Array.from({ length: 30 }, (_, i) => deal(`n${i}`)))).toHaveLength(10);
	});

	it('leaves out who said no, who is not suitable, the closed, the postponed and the already contacted', () => {
		const list = [
			deal('no', { doNotContact: true, due: 'today' }),
			deal('rejected', { rejected: true }),
			deal('unsuitable', { step: 'not_suitable' }),
			deal('lost', { stage: 'lost', contact: 'reply' }),
			deal('later', { followUp: '2099-01-01T05:30:00Z' }),
			deal('called', { contact: 'call' }),
			deal('other-deal', { businessId: 'b-called' })
		];
		expect(ids(list)).toEqual([]);
	});

	it('lists a business once', () => {
		expect(ids([deal('a', { businessId: 'x' }), deal('b', { businessId: 'x' })])).toEqual(['a']);
	});
});

describe('a business closed to contact', () => {
	it('is marked on every deal and left out of the list of the day, though its own flag is off', () => {
		const opps = [{ id: 'o1', version: 1, data: { business: 'b1', stage: 'qualified', title: 'نمونه' } }] as unknown as Parameters<typeof deals>[0];
		const businesses = [{ id: 'b1', version: 1, data: { name: 'کسب‌وکار نمونه', phone: '02112345678' } }] as unknown as Parameters<typeof deals>[1];
		const list = deals(opps, businesses, [], new Date('2026-12-23T08:00:00Z'), 'Asia/Tehran', null, null, new Set(['b1']));
		expect(list[0].doNotContact).toBe(true);
		expect(todayList(list)).toEqual([]);
	});
});

import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), getEntity: vi.fn(), revisions: vi.fn() };
});
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn() }));

import { Problem } from '$lib/api';
import * as auth from '$lib/api/auth';
import * as site from '$lib/api/site';
import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import type { EntityRow, Revision } from '$lib/types';
import { claimsOf, refusal } from './orderData';
import Orders from './orders/+page.svelte';
import DeliveryFirst from './DeliveryFirst.svelte';
import OrderView from './OrderView.svelte';
import { backTo, canCancel, canUnpay, cancelledFrom, inView, moneyWord, movesFrom, orderRow, matches, retentionLine, takesPayment, timeline } from './orders';
import { ORDERS } from './messages';
import { FRESH_MS, newOrders, refreshWaiting } from './waiting.svelte';

const order = (id: string, over: Record<string, unknown> = {}): EntityRow => ({
	id,
	version: 1,
	updated_at: '2026-12-22T08:30:00.000Z',
	data: {
		title: 'سفارش ۱۰۰۱',
		number: 1001,
		state: 'new',
		payment_state: 'unpaid',
		payment_method: 'card',
		lines: [{ slug: 'a', name: 'قاب', price_rial: 1_000_000, qty: 2, total_rial: 2_000_000 }],
		items_rial: 2_000_000,
		delivery_name: 'پیک',
		delivery_rial: 600_000,
		total_rial: 2_600_000,
		name: 'خریدار نمونه',
		mobile: '09120000000',
		province: 'تهران',
		city: 'تهران',
		address: 'نشانی نمونه',
		postal_code: '',
		note: '',
		placed_at: '2026-12-22T08:00:00.000Z',
		...over
	}
});
const rev = (version: number, at: string, data: Record<string, unknown>, over: Partial<Revision> = {}): Revision => ({
	at,
	actor: 'u1',
	actor_kind: 'human',
	actor_name: 'admin',
	event: version === 1 ? 'created' : 'updated',
	version,
	data,
	...over
});
const claim = (id: string, orderId: string, said_at: string, digits = '1234'): EntityRow => ({ id, version: 1, data: { order: orderId, said_at, digits } });

beforeEach(() => {
	vi.resetAllMocks();
});

describe('the moves a screen offers', () => {
	it('are the commands’ own: one step on, and a packed order may be handed over', () => {
		expect(movesFrom('new')).toEqual(['confirmed']);
		expect(movesFrom('confirmed')).toEqual(['packed']);
		expect(movesFrom('packed')).toEqual(['sent', 'delivered']);
		expect(movesFrom('sent')).toEqual(['delivered']);
		expect(movesFrom('delivered')).toEqual([]);
		expect(movesFrom('cancelled')).toEqual([]);
		expect(canCancel('sent')).toBe(true);
		expect(canCancel('delivered')).toBe(false);
		expect(canCancel('cancelled')).toBe(false);
		expect(takesPayment({ payment_state: 'claimed', state: 'new' })).toBe(true);
		expect(takesPayment({ payment_state: 'paid', state: 'new' })).toBe(false);
		expect(takesPayment({ payment_state: 'unpaid', state: 'cancelled' })).toBe(false);
	});
});

describe('the three queues', () => {
	const d = (state: string, payment_state: string, payment_method = 'card') => ({ state, payment_state, payment_method });

	it('new is what nobody has confirmed', () => {
		expect(inView(d('new', 'paid'), 'new')).toBe(true);
		expect(inView(d('confirmed', 'paid'), 'new')).toBe(false);
	});

	it('payments to check are claims, and money on a cancelled order', () => {
		expect(inView(d('new', 'claimed'), 'check')).toBe(true);
		expect(inView(d('cancelled', 'claimed'), 'check')).toBe(true);
		expect(inView(d('cancelled', 'paid'), 'check')).toBe(true);
		for (const p of ['unpaid', 'refunded']) expect(inView(d('cancelled', p), 'check')).toBe(false);
		expect(inView(d('delivered', 'paid'), 'check')).toBe(false);
		expect(moneyWord(d('cancelled', 'claimed'))).toBe(ORDERS.money.claimedCancelled);
		expect(moneyWord(d('cancelled', 'paid'))).toBe(ORDERS.money.paidCancelled);
		expect(inView(d('new', 'unpaid'), 'check')).toBe(false);
	});

	it('to send: accepted, and paid or paid at the door', () => {
		expect(inView(d('confirmed', 'paid'), 'send')).toBe(true);
		expect(inView(d('packed', 'unpaid', 'on_delivery'), 'send')).toBe(true);
		for (const p of ['unpaid', 'claimed', 'refunded']) expect(inView(d('confirmed', p), 'send')).toBe(false);
		expect(inView(d('new', 'paid'), 'send')).toBe(false);
		expect(inView(d('sent', 'paid'), 'send')).toBe(false);
	});

	it('or one state, or every order', () => {
		expect(inView(d('sent', 'paid'), 'state:sent')).toBe(true);
		expect(inView(d('sent', 'paid'), 'state:new')).toBe(false);
		expect(inView(d('cancelled', 'unpaid'), '')).toBe(true);
	});
});

describe('finding an order', () => {
	const d = { number: 1001, name: 'علی كريمي', mobile: '09120000000' };

	it('by number, name or mobile, however it is typed', () => {
		for (const typed of ['۱۰۰۱', '1001', 'کریمی', 'علي ک', '0912 000', '۰۹۱۲۰۰۰', '+98912000', '']) expect(matches(d, typed), typed).toBe(true);
		for (const typed of ['1002', 'رضا', '0935000', '100']) expect(matches(d, typed), typed).toBe(false);
	});

	it('finds nothing by name or mobile once they are erased, only by number', () => {
		expect(matches({ number: 1001 }, '0912000')).toBe(false);
		expect(matches({ number: 1001 }, '1001')).toBe(true);
	});
});

describe('words and rows', () => {
	it('says where the money stands, and how it is to come while it has not', () => {
		expect(moneyWord({ payment_method: 'on_delivery', payment_state: 'unpaid' })).toBe(ORDERS.money.on_delivery);
		expect(moneyWord({ payment_method: 'card', payment_state: 'unpaid' })).toBe(ORDERS.money.unpaid);
		expect(moneyWord({ payment_method: 'card', payment_state: 'claimed' })).toBe(ORDERS.money.claimed);
	});

	it('a row: Persian number, toman, words; nothing of the mobile or address', () => {
		const row = orderRow(order('o1'));
		expect(Object.keys(row.cells)).toEqual(['number', 'placed_at', 'name', 'total', 'state', 'payment']);
		expect(JSON.stringify(row)).not.toContain('09120000000');
		expect(JSON.stringify(row)).not.toContain('نشانی نمونه');
		expect(row.cells.number).toEqual({ state: 'value', value: '۱۰۰۱' });
		expect(row.cells.total).toEqual({ state: 'value', value: '۲۶۰٬۰۰۰ تومان' });
	});

	it('an order placed in euro never shows rial beside its amount, whatever the site counts in', () => {
		const row = orderRow(order('o2', { currency: 'EUR', total_rial: 2600 }));
		const total = String((row.cells.total as { value: string }).value);
		expect(total).toContain('€');
		expect(total).not.toMatch(/تومان|ریال/);
	});
});

describe('the timeline', () => {
	const revisions = [
		rev(3, '2026-12-22T10:00:00.000Z', { state: 'cancelled', payment_state: 'paid' }),
		rev(2, '2026-12-22T09:00:00.000Z', { state: 'new', payment_state: 'paid' }),
		rev(1, '2026-12-22T08:00:00.000Z', { state: 'new', payment_state: 'unpaid' }, { actor: 'visitor', actor_kind: 'visitor', actor_name: null })
	];

	it('shows the buyer as the one who said they paid, once, at the time they said it', () => {
		const moments = timeline(revisions, [claim('c1', 'o1', '2026-12-22T08:10:00.000Z')], { cancel_reason: 'ناموجود شد' });
		expect(moments.map((m) => [m.by.label ?? m.by.name, m.what])).toEqual([
			['admin', ORDERS.events.state(ORDERS.states.cancelled)],
			['admin', ORDERS.events.paid],
			[ORDERS.buyerActor, ORDERS.events.claimed],
			[ORDERS.buyerActor, ORDERS.events.placed]
		]);
		expect(moments[0].detail).toBe(ORDERS.cancelReason('ناموجود شد'));
		expect(moments[2].detail).toBe(ORDERS.digits('۱۲۳۴'));
		expect(cancelledFrom(revisions)).toBe('new');
	});

	it('closing a cancelled order’s money is a line: returned with its day, or nothing came', () => {
		const cancelled = rev(2, '2026-12-22T09:00:00.000Z', { state: 'cancelled', payment_state: 'claimed' });
		const closed = (payment_state: string) => [rev(3, '2026-12-22T10:00:00.000Z', { state: 'cancelled', payment_state }), cancelled, revisions[2]];
		expect(timeline(closed('unpaid'), [], {})[0].what).toBe(ORDERS.events.nothingArrived);
		const back = timeline(closed('refunded'), [], { returned_on: '2026-12-22' })[0];
		expect(back.what).toBe(ORDERS.events.refunded);
		expect(back.detail).toContain('۱۴۰۵');
	});

	it('a version that only carries the claim’s move is not a second «paid» line', () => {
		const moments = timeline(
			[rev(2, '2026-12-22T09:00:00.000Z', { state: 'confirmed', payment_state: 'claimed' }), revisions[2]],
			[claim('c1', 'o1', '2026-12-22T08:10:00.000Z', '')],
			{}
		);
		expect(moments.map((m) => m.what)).toEqual([ORDERS.events.state(ORDERS.states.confirmed), ORDERS.events.claimed, ORDERS.events.placed]);
		expect(moments[1].detail).toBe(ORDERS.digitsBlanked);
	});

	it('a save that moves nothing is an edit, or the yearly erasing when the system made it', () => {
		const same = { state: 'delivered', payment_state: 'paid' };
		const moments = timeline([rev(2, '2028-12-23T00:00:00.000Z', same, { actor: 'system', actor_kind: 'system' }), rev(1, '2026-12-22T08:00:00.000Z', same)], [], {});
		expect(moments[0].what).toBe(ORDERS.events.blanked);
	});
});

describe('a step taken back', () => {
	it('is offered one step at a time; handed over unsent goes back to packed', () => {
		expect(['new', 'confirmed', 'packed', 'sent', 'delivered', 'cancelled'].map((state) => backTo({ state }))).toEqual([null, 'new', 'confirmed', 'packed', 'packed', null]);
		expect(backTo({ state: 'delivered', was_sent: true })).toBe('sent');
		expect(backTo({ state: 'confirmed', blanked_at: '2027-01-01T00:00:00Z' })).toBeNull();
		expect(canUnpay({ state: 'cancelled', payment_state: 'paid' })).toBe(true);
		expect(canUnpay({ payment_state: 'refunded' })).toBe(false);
	});

	it('is a line of the history, with its reason', () => {
		const revisions = [
			rev(3, '2026-12-22T10:00:00.000Z', { state: 'new', payment_state: 'unpaid' }),
			rev(2, '2026-12-22T09:00:00.000Z', { state: 'new', payment_state: 'paid' }),
			rev(1, '2026-12-22T08:00:00.000Z', { state: 'new', payment_state: 'unpaid' })
		];
		const moments = timeline(revisions, [], { backs: [{ version: 3, step: 'payment', reason: 'اشتباه بود' }] });
		expect(moments[0].what).toBe(ORDERS.events.unpaid);
		expect(moments[0].detail).toBe(ORDERS.backWhy('اشتباه بود'));
		const state = timeline(
			[rev(2, '2026-12-22T09:00:00.000Z', { state: 'new', payment_state: 'unpaid' }), rev(1, '2026-12-22T08:00:00.000Z', { state: 'confirmed', payment_state: 'unpaid' })],
			[],
			{ backs: [{ version: 2, step: 'state', reason: '' }] }
		);
		expect(state[0].what).toBe(ORDERS.events.back(ORDERS.states.new));
		expect(state[0].detail).toBeUndefined();
	});
});

describe('what happens to buyers’ details', () => {
	it('says the period the settings hold, and that they are kept with none', () => {
		expect(retentionLine({})).toBe(ORDERS.detailsKept);
		expect(retentionLine({ blank_after_days: null })).toBe(ORDERS.detailsKept);
		expect(retentionLine({ blank_after_days: 90 })).toBe(ORDERS.detailsBlanked('۹۰'));
	});
});

describe('what a shop still needs before it takes an order', () => {
	const tables = (delivery: Record<string, unknown>[], settings: Record<string, unknown>[]) =>
		vi.mocked(entities.listEntities).mockImplementation(async (type) => ({
			items: (type === 'shop_delivery_method' ? delivery : settings).map((data, i) => ({ id: `r${i}`, version: 1, data })),
			next: null
		}));
	const link = async () => (await screen.findByRole('note')).querySelector('a')!.getAttribute('href');

	it('a delivery method first', async () => {
		tables([{ active: false }], []);
		render(DeliveryFirst);
		expect(await link()).toBe('/admin/shop/delivery');
	});

	it('then a way to pay, with no settings saved or both ways off', async () => {
		for (const settings of [[], [{ key: 'site', on_delivery: false, card: false }]]) {
			tables([{ active: true }], settings);
			const { unmount } = render(DeliveryFirst);
			expect(await link()).toBe('/admin/shop/settings');
			unmount();
		}
	});

	it('nothing once it has both', async () => {
		tables([{ active: true }], [{ key: 'site', card: true }]);
		render(DeliveryFirst);
		await waitFor(() => expect(entities.listEntities).toHaveBeenCalledWith('shop_settings', expect.anything()));
		expect(screen.queryByRole('note')).toBeNull();
	});
});

describe('the claims of one order', () => {
	it('reads pages newest first and stops at the order’s own time', async () => {
		const pages = [
			{ items: [claim('c3', 'o2', '2026-12-22T12:00:00.000Z'), claim('c2', 'o1', '2026-12-22T11:00:00.000Z')], next: 'a' },
			{ items: [claim('c1', 'o1', '2026-12-22T08:10:00.000Z'), claim('c0', 'o9', '2026-12-20T00:00:00.000Z')], next: 'b' }
		];
		vi.mocked(entities.listEntities).mockResolvedValueOnce(pages[0]).mockResolvedValueOnce(pages[1]);
		expect((await claimsOf('o1', '2026-12-22T08:00:00.000Z')).map((c) => c.id)).toEqual(['c2', 'c1']);
		expect(entities.listEntities).toHaveBeenCalledTimes(2);
	});

	it('knows a refusal for what it is', () => {
		const p = (status: number, code: string) => new Problem({ status, code, title: '', detail: '' });
		expect(refusal(p(403, 'auth.forbidden'))).toBe('forbidden');
		expect(refusal(p(404, 'module.disabled'))).toBe('off');
		expect(refusal(p(500, 'internal'))).toBeNull();
	});
});

describe('the menu’s count', () => {
	it('asks once for redraws close together, and again when told', async () => {
		vi.useFakeTimers();
		vi.setSystemTime(10 * FRESH_MS);
		vi.mocked(commands.runCommand).mockResolvedValue({ new: 3 });
		newOrders.load();
		newOrders.load();
		expect(commands.runCommand).toHaveBeenCalledTimes(1);
		expect(commands.runCommand).toHaveBeenCalledWith('shop_order.waiting', {});
		refreshWaiting();
		expect(commands.runCommand).toHaveBeenCalledTimes(2);
		vi.useRealTimers();
		await waitFor(() => expect(newOrders.value()).toBe(3));
	});

	it('shows nothing when the answer is refused', async () => {
		vi.mocked(commands.runCommand).mockRejectedValue(new Error('no'));
		refreshWaiting();
		await waitFor(() => expect(newOrders.value()).toBe(0));
	});
});

describe('a person without the permission', () => {
	const forbidden = new Problem({ status: 403, code: 'auth.forbidden', title: '', detail: '' });

	it('is told so on the list, with no retry and no order', async () => {
		vi.mocked(entities.listEntities).mockRejectedValue(forbidden);
		render(Orders);
		await screen.findByText(ORDERS.noAccess);
		expect(screen.queryByRole('button', { name: ORDERS.queue.all })).toBeNull();
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('is told so on an order', async () => {
		vi.mocked(entities.getEntity).mockRejectedValue(forbidden);
		vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: [] });
		render(OrderView, { id: 'o1' });
		await screen.findByText(ORDERS.noAccess);
	});

	it('to change sees the order and no buttons', async () => {
		vi.mocked(entities.getEntity).mockResolvedValue(order('o1'));
		vi.mocked(entities.revisions).mockResolvedValue([]);
		vi.mocked(entities.listEntities).mockRejectedValue(forbidden);
		vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['shop_order:read'] });
		render(OrderView, { id: 'o1' });
		await screen.findByText(ORDERS.readOnly);
		expect(screen.getByText(ORDERS.claimsOff)).toBeTruthy();
		expect(screen.queryByRole('button', { name: ORDERS.confirmPayment })).toBeNull();
		expect(screen.queryByRole('button', { name: ORDERS.cancel })).toBeNull();
	});
});

describe('an order whose payment claim is hidden', () => {
	it('offers nothing about a claim the person cannot see', async () => {
		vi.mocked(entities.getEntity).mockResolvedValue(order('o1', { state: 'cancelled', payment_state: 'paid', cancel_reason: 'x' }));
		vi.mocked(entities.revisions).mockResolvedValue([]);
		vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 403, code: 'auth.forbidden', title: '', detail: '' }));
		vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['shop_order:read', 'shop_order:write'] });
		render(OrderView, { id: 'o1' });
		await screen.findByText(ORDERS.claimsOff);
		expect(screen.getByRole('button', { name: ORDERS.returnMoney })).toBeTruthy();
		expect(screen.queryByRole('button', { name: ORDERS.unpay })).toBeNull();
	});
});

describe('the order page', () => {
	async function show(data: Record<string, unknown>) {
		vi.mocked(entities.getEntity).mockResolvedValue(order('o1', data));
		vi.mocked(entities.revisions).mockResolvedValue([]);
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] });
		render(OrderView, { id: 'o1' });
		const next = (await screen.findByRole('heading', { name: ORDERS.next })).closest('section')!;
		return within(next);
	}
	const names = (scope: ReturnType<typeof within>) => scope.queryAllByRole('button').map((b: HTMLElement) => b.textContent?.trim());

	it('a new order: confirm first, for its buyer has been shown no card yet', async () => {
		expect(names(await show({}))).toEqual([ORDERS.move.confirmed, ORDERS.confirmPayment, ORDERS.cancel]);
	});

	it('a confirmed card order: the money first, then the step, then cancel', async () => {
		expect(names(await show({ state: 'confirmed' })).slice(0, 3)).toEqual([ORDERS.confirmPayment, ORDERS.move.packed, ORDERS.cancel]);
	});

	it('sending asks for a tracking code, which may be left empty', async () => {
		const scope = await show({ payment_method: 'on_delivery', state: 'packed' });
		vi.mocked(commands.runCommand).mockResolvedValue({});
		scope.getByRole('button', { name: ORDERS.move.sent }).click();
		const dialog = within(await screen.findByRole('dialog'));
		await fireEvent.input(dialog.getByLabelText(ORDERS.trackingCode, { exact: false }), { target: { value: ' 2113-044 ' } });
		dialog.getByRole('button', { name: ORDERS.sendYes }).click();
		await waitFor(() =>
			expect(commands.runCommand).toHaveBeenCalledWith('shop_order.set_state', {
				id: 'o1',
				state: 'sent',
				tracking_code: '2113-044',
				seen_state: 'packed',
				seen_payment: 'unpaid'
			})
		);
	});

	it('paid at the door: the step first', async () => {
		expect(names(await show({ payment_method: 'on_delivery', state: 'packed' }))).toEqual([ORDERS.move.sent, ORDERS.move.delivered, ORDERS.confirmPayment, ORDERS.cancel, ORDERS.backStep(ORDERS.states.confirmed)]);
	});

	it('cancelled: no move at all', async () => {
		const scope = await show({ state: 'cancelled', cancel_reason: 'x' });
		expect(names(scope)).toEqual([]);
		expect(scope.getByText(ORDERS.nothingLeft)).toBeTruthy();
	});

	it.each([
		['claimed', ORDERS.cancelClaimed],
		['paid', ORDERS.cancelPaid]
	])('cancelling a %s order says what to do about the money', async (payment_state, words) => {
		const scope = await show({ payment_state });
		scope.getByRole('button', { name: ORDERS.cancel }).click();
		expect((await screen.findByRole('dialog')).textContent).toContain(words);
	});

	it.each([
		['claimed', [ORDERS.returnMoney, ORDERS.nothingCame]],
		['paid', [ORDERS.returnMoney, ORDERS.unpay]],
		['refunded', []]
	])('a cancelled, %s order offers to close its money', async (payment_state, buttons) => {
		const scope = await show({ state: 'cancelled', payment_state, cancel_reason: 'x' });
		expect(names(scope)).toEqual(buttons);
	});

	/** Opens the dialog of money given back, on a device in Los Angeles. */
	async function returning(at: string, zone: string | null) {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(new Date(at));
		if (zone) vi.mocked(site.siteInfo).mockResolvedValue({ timezone: zone } as never);
		else vi.mocked(site.siteInfo).mockRejectedValue(new Error('no'));
		const scope = await show({ state: 'cancelled', payment_state: 'claimed', cancel_reason: 'x' });
		vi.mocked(commands.runCommand).mockReset();
		vi.mocked(commands.runCommand).mockResolvedValue({});
		scope.getByRole('button', { name: ORDERS.returnMoney }).click();
		const yes = await screen.findByRole('button', { name: ORDERS.returnYes });
		await new Promise((done) => setTimeout(done));
		yes.click();
	}

	describe('the day money is given back is the site’s, not the device’s', () => {
		beforeAll(() => {
			vi.stubEnv('TZ', 'America/Los_Angeles');
			// The stub must reach Date, or these cases prove nothing.
			expect(new Date('2026-12-28T12:00:00Z').getTimezoneOffset()).toBe(480);
		});
		afterAll(() => void vi.unstubAllEnvs());
		afterEach(() => void vi.useRealTimers());

		// A minute before and after midnight in Tehran and in Lisbon.
		for (const [zone, at, day] of [
			['Asia/Tehran', '2026-12-28T20:29:00Z', '2026-12-28'],
			['Asia/Tehran', '2026-12-28T20:31:00Z', '2026-12-29'],
			['Europe/Lisbon', '2026-06-30T22:59:00Z', '2026-06-30'],
			['Europe/Lisbon', '2026-06-30T23:01:00Z', '2026-07-01']
		] as const) {
			it(`on a site in ${zone} at ${at} it is ${day}`, async () => {
				await returning(at, zone);
				await waitFor(() =>
					expect(commands.runCommand).toHaveBeenCalledWith('shop_order.close_money', {
						id: 'o1',
						outcome: 'returned',
						day,
						seen_state: 'cancelled',
						seen_payment: 'claimed'
					})
				);
			});
		}

		it('confirmed before the time zone has answered, is sent when it does', async () => {
			let answer: (v: never) => void = () => {};
			vi.mocked(site.siteInfo).mockReturnValue(new Promise((done) => (answer = done)));
			const scope = await show({ state: 'cancelled', payment_state: 'claimed', cancel_reason: 'x' });
			vi.mocked(commands.runCommand).mockReset();
			vi.mocked(commands.runCommand).mockResolvedValue({});
			scope.getByRole('button', { name: ORDERS.returnMoney }).click();
			(await screen.findByRole('button', { name: ORDERS.returnYes })).click();
			await new Promise((done) => setTimeout(done));
			expect(commands.runCommand).not.toHaveBeenCalled();
			expect(screen.queryByText(ORDERS.dayWrong)).toBeNull();
			answer({ timezone: 'Asia/Tehran' } as never);
			await waitFor(() => expect(commands.runCommand).toHaveBeenCalledOnce());
		});

		it('is asked for, and nothing is sent, when the time zone cannot be read', async () => {
			await returning('2026-12-28T21:30:00Z', null);
			await screen.findByText(ORDERS.dayWrong);
			expect(commands.runCommand).not.toHaveBeenCalled();
		});
	});

	it('a move refused as no longer possible is said in words and the order is read again', async () => {
		const scope = await show({ payment_method: 'on_delivery' });
		vi.mocked(commands.runCommand).mockRejectedValue(
			new Problem({ status: 422, code: 'validation.failed', title: '', detail: '', error_codes: { '/state': 'move' } })
		);
		scope.getByRole('button', { name: ORDERS.move.confirmed }).click();
		await screen.findByText(ORDERS.stale);
		expect(commands.runCommand).toHaveBeenCalledWith('shop_order.set_state', { id: 'o1', state: 'confirmed', seen_state: 'new', seen_payment: 'unpaid' });
		expect(entities.getEntity).toHaveBeenCalledTimes(2);
	});

	it('an action from an old screen is not done: what changed is said and the order is shown fresh', async () => {
		const scope = await show({});
		vi.mocked(entities.getEntity).mockResolvedValue(order('o1', { payment_state: 'paid' }));
		vi.mocked(commands.runCommand).mockRejectedValue(
			new Problem({ status: 422, code: 'validation.failed', title: '', detail: '', error_codes: { '/seen_state': 'stale' } })
		);
		scope.getByRole('button', { name: ORDERS.cancel }).click();
		const dialog = await screen.findByRole('dialog');
		expect(dialog.textContent).not.toContain(ORDERS.cancelPaid);
		within(dialog).getByRole('textbox', { name: ORDERS.reason });
		await fireEvent.input(within(dialog).getByRole('textbox', { name: ORDERS.reason }), { target: { value: 'x' } });
		within(dialog).getByRole('button', { name: ORDERS.cancelYes }).click();
		const said = await screen.findByRole('alert');
		expect(said.textContent).toContain(ORDERS.moneyChanged(ORDERS.money.unpaid, ORDERS.money.paid));
		expect(screen.queryByRole('button', { name: ORDERS.confirmPayment })).toBeNull();
	});

	it('keeps the buyer out of the page’s title', async () => {
		await show({});
		expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(ORDERS.order('۱۰۰۱'));
	});
});

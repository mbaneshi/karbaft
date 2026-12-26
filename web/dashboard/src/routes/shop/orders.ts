/** The order screens' pure logic: rows, the day's three queues, the allowed moves and the timeline. */
import type { Row } from '$lib/api/daftar';
import { whoActed } from '$lib/actors';
import { faDigits, latinDigits } from '$lib/components/digits';
import { formatJ, fromIso } from '$lib/components/jalaliCalendar';
import { ownCurrency, showAmount } from '$lib/money';
import type { EntityRow, Revision } from '$lib/types';
import { ORDERS } from './messages';

export const STEPS = ['new', 'confirmed', 'packed', 'sent', 'delivered'] as const;
export type Step = (typeof STEPS)[number];
export type State = Step | 'cancelled';
export type PaymentState = 'unpaid' | 'claimed' | 'paid' | 'refunded';

export const text = (v: unknown) => (typeof v === 'string' ? v : '');
const num = (v: unknown) => (typeof v === 'number' ? v : 0);

export const stateOf = (data: Record<string, unknown>) => (text(data.state) || 'new') as State;
export const paymentOf = (data: Record<string, unknown>) => (text(data.payment_state) || 'unpaid') as PaymentState;
export const methodOf = (data: Record<string, unknown>) => (data.payment_method === 'card' ? 'card' : 'on_delivery');

export const stateWord = (s: State) => ORDERS.states[s] ?? s;

/** Where the money stands: the state, or for an unpaid order the way it is to be paid. */
export function moneyWord(data: Record<string, unknown>): string {
	const p = paymentOf(data);
	const owed = moneyCase(data);
	if (owed) return owed === 'claimed' ? ORDERS.money.claimedCancelled : ORDERS.money.paidCancelled;
	if (p !== 'unpaid') return ORDERS.money[p] ?? p;
	return methodOf(data) === 'card' ? ORDERS.money.unpaid : ORDERS.money.on_delivery;
}

/** A cancelled order whose money is still open: to be checked, or to be returned. */
export function moneyCase(data: Record<string, unknown>): 'claimed' | 'paid' | null {
	const p = paymentOf(data);
	return stateOf(data) === 'cancelled' && (p === 'claimed' || p === 'paid') ? p : null;
}

/** What differs between two readings of one order, in words. */
export function changes(before: Record<string, unknown>, after: Record<string, unknown>): string[] {
	const said: string[] = [];
	if (stateOf(before) !== stateOf(after)) said.push(ORDERS.stateChanged(stateWord(stateOf(before)), stateWord(stateOf(after))));
	if (paymentOf(before) !== paymentOf(after)) said.push(ORDERS.moneyChanged(moneyWord(before), moneyWord(after)));
	return said;
}

export const numberOf = (data: Record<string, unknown>) => faDigits(num(data.number));

/** A queue the owner works through, or one state; empty for every order. */
export type View = '' | 'new' | 'check' | 'send' | `state:${State}`;

export function inView(data: Record<string, unknown>, view: View): boolean {
	if (view === '') return true;
	const state = stateOf(data);
	if (view === 'new') return state === 'new';
	if (view === 'check') return paymentOf(data) === 'claimed' || moneyCase(data) !== null;
	// What leaves the shop: accepted, and either paid or to be paid at the door.
	if (view === 'send') {
		return (state === 'confirmed' || state === 'packed') && (paymentOf(data) === 'paid' || (methodOf(data) === 'on_delivery' && paymentOf(data) === 'unpaid'));
	}
	return view === `state:${state}`;
}

/** An order as a table row. */
export function orderRow(r: EntityRow): Row {
	const d = r.data;
	return {
		key: r.id,
		version: r.version,
		cells: {
			number: { state: 'value', value: numberOf(d) },
			placed_at: { state: 'value', value: text(d.placed_at) || null },
			name: { state: 'value', value: text(d.name) || null },
			total: { state: 'value', value: showAmount(num(d.total_rial), ownCurrency(d)) },
			state: { state: 'value', value: stateWord(stateOf(d)) },
			payment: { state: 'value', value: moneyWord(d) }
		}
	};
}

/** The one-step moves from a state (`shop_order.set_state`); a packed order may be handed over unsent. */
export function movesFrom(state: State): Exclude<Step, 'new'>[] {
	const next: Partial<Record<State, Exclude<Step, 'new'>[]>> = { new: ['confirmed'], confirmed: ['packed'], packed: ['sent', 'delivered'], sent: ['delivered'] };
	return next[state] ?? [];
}

/** `shop_order.confirm_payment` takes an unpaid or claimed order that is not cancelled. */
export function takesPayment(data: Record<string, unknown>): boolean {
	const p = paymentOf(data);
	return (p === 'unpaid' || p === 'claimed') && stateOf(data) !== 'cancelled';
}

export const canCancel = (state: State) => state !== 'delivered' && state !== 'cancelled';

/** Where `shop_order.step_back` takes the order; null when there is no step to take back. */
export function backTo(data: Record<string, unknown>): Step | null {
	if (data.blanked_at) return null;
	const before: Partial<Record<State, Step>> = { confirmed: 'new', packed: 'confirmed', sent: 'packed', delivered: data.was_sent ? 'sent' : 'packed' };
	return before[stateOf(data)] ?? null;
}

/** A confirmation that the money arrived can be taken back. */
export const canUnpay = (data: Record<string, unknown>) => !data.blanked_at && paymentOf(data) === 'paid';

/** What happens to buyers' details, as the settings row says (`shop_order.retention` reads it). */
export function retentionLine(settings: Record<string, unknown>): string {
	const days = num(settings.blank_after_days);
	return days ? ORDERS.detailsBlanked(faDigits(days)) : ORDERS.detailsKept;
}

export interface Line {
	name: string;
	qty: number;
	price_rial: number;
	total_rial: number;
}

export function linesOf(data: Record<string, unknown>): Line[] {
	const lines = Array.isArray(data.lines) ? (data.lines as Record<string, unknown>[]) : [];
	return lines.map((l) => ({ name: text(l.name), qty: num(l.qty), price_rial: num(l.price_rial), total_rial: num(l.total_rial) }));
}

export interface Moment {
	key: string;
	at: string;
	/** Who: a word such as «خریدار», a person's username, or both. */
	by: { label?: string; name?: string };
	what: string;
	detail?: string;
}

/** The state an order was in just before it was cancelled, as far as the history tells. */
export function cancelledFrom(revisions: Revision[]): State | undefined {
	for (const r of revisions) {
		const s = text(r.data?.state) as State;
		if (s && s !== 'cancelled') return s;
	}
	return undefined;
}

/**
 * The order's history, newest first: its saved versions, and each payment
 * claim as the buyer's own words at the time they said it. A claim's move to
 * «claimed» is told by the claim, never by a later version that carries it.
 */
export function timeline(revisions: Revision[], claims: EntityRow[], data: Record<string, unknown>): Moment[] {
	const moments: Moment[] = claims.map((c) => {
		const digits = text(c.data.digits);
		return {
			key: `claim-${c.id}`,
			at: text(c.data.said_at) || c.updated_at || '',
			by: { label: ORDERS.buyerActor },
			what: ORDERS.events.claimed,
			detail: digits ? ORDERS.digits(faDigits(digits)) : ORDERS.digitsBlanked
		};
	});
	const oldest = [...revisions].reverse();
	oldest.forEach((r, i) => {
		const now = r.data ?? {};
		const before = oldest[i - 1]?.data ?? {};
		const by = r.actor_kind === 'visitor' ? { label: ORDERS.buyerActor } : whoActed(r);
		const add = (what: string, detail?: string) => moments.push({ key: `v${r.version}-${what}`, at: r.at, by, what, detail });
		if (r.event === 'created') return add(ORDERS.events.placed);
		const backs = Array.isArray(data.backs) ? (data.backs as Record<string, unknown>[]) : [];
		const back = backs.find((b) => b.version === r.version);
		if (back) {
			const reason = text(back.reason);
			const what = back.step === 'payment' ? ORDERS.events.unpaid : ORDERS.events.back(stateWord((text(now.state) || 'new') as State));
			return add(what, reason ? ORDERS.backWhy(reason) : undefined);
		}
		const count = moments.length;
		const state = text(now.state) as State;
		if (state && state !== text(before.state)) {
			const reason = text(data.cancel_reason);
			add(ORDERS.events.state(stateWord(state)), state === 'cancelled' && reason ? ORDERS.cancelReason(reason) : undefined);
		}
		const paid = now.payment_state;
		if (paid !== before.payment_state && paid === 'paid') add(ORDERS.events.paid);
		if (paid !== before.payment_state && paid === 'refunded') {
			const day = text(data.returned_on);
			add(ORDERS.events.refunded, day ? ORDERS.events.returnedOn(formatJ(fromIso(day)!)) : undefined);
		}
		// Only closing a claim takes it back to unpaid.
		if (paid === 'unpaid' && before.payment_state === 'claimed') add(ORDERS.events.nothingArrived);
		if (moments.length === count) add(r.actor_kind === 'system' ? ORDERS.events.blanked : ORDERS.events.edited);
	});
	// A stable sort: of two things at one instant the later written stays on top.
	const time = (m: Moment) => Date.parse(m.at) || 0;
	return moments.reverse().sort((a, b) => time(b) - time(a));
}

/** Text as it is compared: one letter for ي/ی and ك/ک, Latin digits, no case, joiners or outer spaces. */
const folded = (s: string) =>
	latinDigits(s)
		.replace(/ي/g, 'ی')
		.replace(/ك/g, 'ک')
		.replace(/\u200c/g, ' ')
		.replace(/\s+/g, ' ')
		.trim()
		.toLowerCase();

/** Whether an order is the one looked for: its number, its buyer's name or mobile. */
export function matches(data: Record<string, unknown>, typed: string): boolean {
	const want = folded(typed);
	if (!want) return true;
	const digits = want.replace(/[^0-9]/g, '');
	const mobile = latinDigits(text(data.mobile)).replace(/[^0-9]/g, '');
	// «0912…», «+98912…» and «912…» are one number: compare without the prefix.
	const bare = (n: string) => n.replace(/^(0098|98|0)/, '');
	const asPhone = /^[0-9+ -]+$/.test(want) && digits.length >= 4;
	return String(num(data.number)) === want || folded(text(data.name)).includes(want) || (asPhone && mobile !== '' && mobile.includes(bare(digits)));
}

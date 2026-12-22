/**
 * The sales numbers board (#377): counts from the CRM's own activities and
 * opportunities, computed in the browser. Pure functions.
 */
import type { EntityRow } from '$lib/types';
import { CUSTOMER, LEGACY, STAGES, dayIn, type Stage } from '../../crm/logic';
import type { Payment, StageChange } from '$lib/api/crm';

/** The pioneer goal of #377: ten paying clinics. */
export const GOAL_WON = 10;
export const DAYS = 14;
export const WEEKS = 8;

const str = (v: unknown): string => (typeof v === 'string' ? v : '');
const DAY_MS = 86_400_000;

/** `YYYY-MM-DD` moved by `n` days. */
export function addDays(day: string, n: number): string {
	return new Date(Date.parse(`${day}T00:00:00Z`) + n * DAY_MS).toISOString().slice(0, 10);
}

/** The Saturday that starts the week of `day` (the Iranian week). */
export function weekStart(day: string): string {
	const dow = new Date(`${day}T00:00:00Z`).getUTCDay();
	return addDays(day, -((dow + 1) % 7));
}

/** The last `n` days ending today in `tz`, oldest first. */
export function lastDays(now: Date, tz: string, n: number): string[] {
	const today = dayIn(now, tz);
	return Array.from({ length: n }, (_, i) => addDays(today, i - (n - 1)));
}

/** The day of an instant in `tz`, or '' when it is not a date. */
function dayOf(at: unknown, tz: string): string {
	const d = new Date(str(at));
	return str(at) && !Number.isNaN(d.getTime()) ? dayIn(d, tz) : '';
}

export interface Counts {
	calls: number;
	messages: number;
	replies: number;
	demos: number;
}

const ZERO: Counts = { calls: 0, messages: 0, replies: 0, demos: 0 };

/** Which count an activity kind adds to; a note, a meeting and an opened link add to none. */
function bump(c: Counts, kind: string) {
	if (kind === 'call') c.calls++;
	else if (kind === 'message' || kind === 'outreach_sent') c.messages++;
	else if (kind === 'reply') c.replies++;
	else if (kind === 'demo') c.demos++;
}

export interface DayRow extends Counts {
	day: string;
}

/** One row per day of `days`, counting the activities that happened on it. */
export function daily(activities: EntityRow[], days: string[], tz: string): DayRow[] {
	const by = new Map(days.map((day) => [day, { day, ...ZERO }]));
	for (const a of activities) {
		const row = by.get(dayOf(a.data.occurred_at, tz));
		if (row) bump(row, str(a.data.kind));
	}
	return [...by.values()];
}

export interface WeekRow extends Counts {
	/** The Saturday the week starts on. */
	week: string;
	won: number;
}

/** The last `n` weeks ending with this one, oldest first; a won deal counts in the week it was closed. */
export function weekly(activities: EntityRow[], opps: EntityRow[], now: Date, tz: string, n: number): WeekRow[] {
	const current = weekStart(dayIn(now, tz));
	const by = new Map(Array.from({ length: n }, (_, i) => addDays(current, (i - (n - 1)) * 7)).map((week) => [week, { week, ...ZERO, won: 0 }]));
	for (const a of activities) {
		const day = dayOf(a.data.occurred_at, tz);
		const row = day ? by.get(weekStart(day)) : undefined;
		if (row) bump(row, str(a.data.kind));
	}
	for (const o of opps) {
		if (!CUSTOMER.includes(o.data.stage as Stage)) continue;
		const day = dayOf(o.data.won_at, tz);
		const row = day ? by.get(weekStart(day)) : undefined;
		if (row) row.won++;
	}
	return [...by.values()];
}

export interface Totals {
	/** Deals that are neither won, lost nor in onboarding. */
	open: number;
	/** Deals with a demo attached. */
	withDemo: number;
	/** Won deals, onboarding included. */
	won: number;
	/** Whole rials (ADR 0003) of the won deals that have a contract value. */
	wonValueRial: number;
	lost: number;
	goal: number;
	/** Calls and messages in the period. */
	contacts: number;
	replies: number;
	/** Replies per hundred messages in the period; null when no message was sent. */
	replyRate: number | null;
}

/** The board's headline numbers: deals as they stand now, contacts over `rows`. */
export function totals(opps: EntityRow[], rows: Counts[]): Totals {
	const t: Totals = { open: 0, withDemo: 0, won: 0, wonValueRial: 0, lost: 0, goal: GOAL_WON, contacts: 0, replies: 0, replyRate: null };
	for (const o of opps) {
		const stage = str(o.data.stage);
		if (CUSTOMER.includes(stage as Stage)) {
			t.won++;
			if (typeof o.data.won_value_rial === 'number') t.wonValueRial += o.data.won_value_rial;
		} else if (stage === 'lost') t.lost++;
		else t.open++;
		if (str(o.data.demo_url)) t.withDemo++;
	}
	let messages = 0;
	for (const r of rows) {
		t.contacts += r.calls + r.messages;
		t.replies += r.replies;
		messages += r.messages;
	}
	t.replyRate = messages > 0 ? Math.round((t.replies / messages) * 100) : null;
	return t;
}

/** A count that was read, or null when there was no data to read it from ("unknown", never a guess). */
export type Known = number | null;

export interface Commercial {
	/** Deals now at "qualified" or further along, lost ones left out. */
	qualified: number;
	/** Deals with a reply on record, or now at "responded" or further along. */
	conversations: Known;
	/** Deals with a demo site attached. */
	demosPrepared: number;
	/** Deals with a demo activity on record. */
	demosPresented: Known;
	/** Deals now at "proposal sent" or further along. */
	proposals: number;
	/** Deals now at "negotiation". */
	negotiations: number;
	/** Distinct businesses with a verified payment, never counted from a stage; null when payments could not be read. */
	paying: Known;
	/** Deals at a customer stage with no verified payment. */
	unverified: Known;
	collectedRial: Known;
	goal: number;
	lost: number;
	/** Deals that still hold a legacy stage, by stage; empty when none does. */
	legacy: { stage: Stage; count: number }[];
	/** Lost deals by their recorded reason, most frequent first; '' is a lost deal with no reason. */
	lostReasons: { reason: string; count: number }[];
}

const at = (stage: Stage) => STAGES.indexOf(stage);

/**
 * The founder's commercial counts. Every number comes from a deal's present
 * stage, a recorded activity or a recorded payment: a deal that was lost counts
 * only as lost. `activities` and `payments` are null when they could not be
 * read; the counts that need them are then unknown.
 */
export function commercial(opps: EntityRow[], activities: EntityRow[] | null, payments: Payment[] | null): Commercial {
	const withKind = (kind: string) => new Set((activities ?? []).filter((a) => a.data.kind === kind).map((a) => str(a.data.opportunity)));
	const replied = withKind('reply');
	const shown = withKind('demo');
	const c: Commercial = {
		qualified: 0,
		conversations: activities ? 0 : null,
		demosPrepared: 0,
		demosPresented: activities ? 0 : null,
		proposals: 0,
		negotiations: 0,
		// The deal's own business when a payment names none (a deal without one).
		paying: payments ? new Set(payments.map((p) => p.business || p.opportunity)).size : null,
		unverified: payments ? 0 : null,
		collectedRial: payments ? payments.reduce((sum, p) => sum + p.amount_rial, 0) : null,
		goal: GOAL_WON,
		lost: 0,
		legacy: [],
		lostReasons: []
	};
	const legacy = new Map<Stage, number>();
	const reasons = new Map<string, number>();
	for (const o of opps) {
		const stage = (STAGES.includes(o.data.stage as Stage) ? o.data.stage : 'discovered') as Stage;
		if (LEGACY.includes(stage)) legacy.set(stage, (legacy.get(stage) ?? 0) + 1);
		if (str(o.data.demo_url)) c.demosPrepared++;
		if (c.demosPresented !== null && shown.has(o.id)) c.demosPresented++;
		if (stage === 'lost') {
			c.lost++;
			const reason = str(o.data.lost_reason).trim();
			reasons.set(reason, (reasons.get(reason) ?? 0) + 1);
			if (c.conversations !== null && replied.has(o.id)) c.conversations++;
			continue;
		}
		if (at(stage) >= at('qualified')) c.qualified++;
		if (c.conversations !== null && (replied.has(o.id) || at(stage) >= at('responded'))) c.conversations++;
		if (at(stage) >= at('proposal')) c.proposals++;
		if (stage === 'negotiation') c.negotiations++;
		if (c.unverified !== null && CUSTOMER.includes(stage) && !payments?.some((p) => p.opportunity === o.id)) c.unverified++;
	}
	c.legacy = LEGACY.filter((s) => legacy.has(s)).map((s) => ({ stage: s, count: legacy.get(s) ?? 0 }));
	c.lostReasons = [...reasons.entries()].map(([reason, count]) => ({ reason, count })).sort((a, b) => b.count - a.count || a.reason.localeCompare(b.reason, 'fa'));
	return c;
}

/** The steps of the founder's funnel whose conversion is shown. */
export const STEPS: [Stage, Stage][] = [
	['qualified', 'contacted'],
	['contacted', 'responded'],
	['responded', 'meeting'],
	['meeting', 'proposal'],
	['proposal', 'payment_received']
];

export interface Conversion {
	from: Stage;
	to: Stage;
	/** Deals with a recorded entry into `from`. */
	entered: number;
	/** Of those, the ones with a later recorded entry into `to`. */
	moved: number;
}

/**
 * Conversion from recorded changes only. A deal that skipped `to`, or reached
 * it before recording began, is not taken to have passed it: nothing is
 * inferred from a present stage. `changes` are oldest first.
 */
export function conversions(changes: StageChange[]): Conversion[] {
	const path = new Map<string, string[]>();
	for (const c of changes) path.set(c.opportunity, [...(path.get(c.opportunity) ?? []), c.to]);
	return STEPS.map(([from, to]) => {
		let entered = 0;
		let moved = 0;
		for (const stages of path.values()) {
			const start = stages.indexOf(from);
			if (start < 0) continue;
			entered++;
			if (stages.indexOf(to, start + 1) > start) moved++;
		}
		return { from, to, entered, moved };
	});
}

/** How many deals stand at each stage now. */
export function atStage(opps: EntityRow[]): Record<Stage, number> {
	const out = Object.fromEntries(STAGES.map((s) => [s, 0])) as Record<Stage, number>;
	for (const o of opps) out[(STAGES.includes(o.data.stage as Stage) ? o.data.stage : 'discovered') as Stage]++;
	return out;
}

/** Deals and paying businesses by acquisition source; `paying` is null when payments could not be read. */
export function bySource(opps: EntityRow[], payments: Payment[] | null): { source: string; deals: number; paying: number | null }[] {
	const groups = new Map<string, EntityRow[]>();
	for (const o of opps) {
		const source = str(o.data.acquisition_source) || 'unknown';
		groups.set(source, [...(groups.get(source) ?? []), o]);
	}
	return [...groups.entries()]
		.map(([source, list]) => {
			const ids = new Set(list.map((o) => o.id));
			const paying = payments ? new Set(payments.filter((p) => ids.has(p.opportunity)).map((p) => p.business || p.opportunity)).size : null;
			return { source, deals: list.length, paying };
		})
		.sort((a, b) => b.deals - a.deals || a.source.localeCompare(b.source));
}

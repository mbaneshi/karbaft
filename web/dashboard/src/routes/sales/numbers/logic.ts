/**
 * The sales numbers board (#377): counts from the CRM's own activities and
 * opportunities, computed in the browser. Pure functions.
 */
import type { EntityRow } from '$lib/types';
import { dayIn } from '../../crm/logic';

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
		if (o.data.stage !== 'won' && o.data.stage !== 'onboarding') continue;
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
		if (stage === 'won' || stage === 'onboarding') {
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

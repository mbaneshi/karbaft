/**
 * The sales desk (#377): one row per deal, joined from the CRM's own records.
 * Pure functions; the page does the reads through the generic entity API.
 */
import type { EntityRow } from '$lib/types';
import { toUtc } from '$lib/widgets/datetime';
import { CLOSED, CUSTOMER, STAGES, dayIn, type Stage } from '../crm/logic';
import type { Payment } from '$lib/api/crm';

export interface Deal {
	id: string;
	/** The stored record, for an update that keeps every other field. */
	row: EntityRow;
	title: string;
	stage: Stage;
	businessId: string;
	business: string;
	category: string;
	city: string;
	phone: string;
	doNotContact: boolean;
	/** ISO instant of the next follow-up, or '' when none is set. */
	followUp: string;
	/** `overdue` and `today` only on an open deal. */
	due: 'overdue' | 'today' | null;
	/** The newest activity of the deal, if any was read. */
	last: { kind: string; at: string } | null;
	hasDemo: boolean;
	stale: boolean;
	/** The username of who works the deal; '' when none is set. */
	owner: string;
	/** The next thing to do, in the owner's words; '' when none is set. */
	nextAction: string;
	/** How the deal came to us; 'unknown' until someone says. */
	source: string;
	/** Its verified payments; null when payments could not be read. */
	payments: Payment[] | null;
	/** Where and when the business was found, and what was seen then. */
	found: { source: string; at: string; restrictions: string; finding: string };
	/** What a person still has to find out, worked out here and never stored. */
	missing: Missing[];
	/** The next step a person chose; 'none' until someone does. */
	step: string;
	stepReason: string;
	/** A customer stage with no verified payment behind it. */
	unverified: boolean;
	/** Whole rials (ADR 0003): the contract value once won, the estimate before. */
	valueRial: number | null;
}

export type Missing = 'phone' | 'website' | 'address' | 'person';

/** What the records lack. `people` is null when contacts could not be read. */
export function missingFacts(business: Record<string, unknown>, businessId: string, people: Set<string> | null): Missing[] {
	const out: Missing[] = (['phone', 'website', 'address'] as const).filter((f) => !str(business[f]).trim());
	if (people && !people.has(businessId)) out.push('person');
	return out;
}

export interface Filters {
	stage: Stage | '';
	city: string;
	category: string;
	query: string;
	dueOnly: boolean;
	/** Open deals at "qualified" or further that lack an owner or a next action. */
	gapsOnly: boolean;
}

export const NO_FILTERS: Filters = { stage: '', city: '', category: '', query: '', dueOnly: false, gapsOnly: false };

/** The founder's rule: every qualified deal still being worked has an owner and a next action. */
export function missingOwnerOrAction(d: Deal): boolean {
	const worked = d.stage !== 'discovered' && d.stage !== 'lost' && !CUSTOMER.includes(d.stage);
	return worked && (!d.owner || !d.nextAction);
}

const str = (v: unknown): string => (typeof v === 'string' ? v : '');
const num = (v: unknown): number | null => (typeof v === 'number' && Number.isFinite(v) ? v : null);

/** Whether an open deal's follow-up day is before today, today, or neither (in `tz`). */
export function dueState(at: string, stage: Stage, now: Date, tz: string): Deal['due'] {
	if (!at || CLOSED.includes(stage)) return null;
	const d = new Date(at);
	if (Number.isNaN(d.getTime())) return null;
	const day = dayIn(d, tz);
	const today = dayIn(now, tz);
	return day < today ? 'overdue' : day === today ? 'today' : null;
}

/** Opportunity id → its newest activity. */
export function lastActivities(activities: EntityRow[]): Map<string, { kind: string; at: string }> {
	const out = new Map<string, { kind: string; at: string }>();
	for (const a of activities) {
		const opp = str(a.data.opportunity);
		const at = str(a.data.occurred_at);
		if (!opp || !at) continue;
		const seen = out.get(opp);
		if (!seen || at > seen.at) out.set(opp, { kind: str(a.data.kind), at });
	}
	return out;
}

/** One row per opportunity; a deal whose business could not be read keeps its title. */
export function deals(
	opps: EntityRow[],
	businesses: EntityRow[],
	activities: EntityRow[],
	now: Date,
	tz: string,
	payments: Payment[] | null = null,
	contacts: EntityRow[] | null = null
): Deal[] {
	const people = contacts && new Set(contacts.filter((c) => str(c.data.name).trim()).map((c) => str(c.data.business)));
	const biz = new Map(businesses.map((b) => [b.id, b.data]));
	const last = lastActivities(activities);
	return opps.map((o) => {
		const stage = STAGES.includes(o.data.stage as Stage) ? (o.data.stage as Stage) : 'discovered';
		const businessId = str(o.data.business);
		const b = biz.get(businessId) ?? {};
		const followUp = str(o.data.next_follow_up);
		return {
			id: o.id,
			row: o,
			title: str(o.data.title),
			stage,
			businessId,
			business: str(b.name),
			category: str(b.category),
			city: str(b.city),
			phone: str(b.phone),
			doNotContact: b.do_not_contact === true,
			followUp,
			due: dueState(followUp, stage, now, tz),
			last: last.get(o.id) ?? null,
			hasDemo: str(o.data.demo_url) !== '',
			stale: o.data.stale === true,
			owner: str(o.data.owner),
			nextAction: str(o.data.next_action),
			source: str(o.data.acquisition_source) || 'unknown',
			found: { source: str(b.source), at: str(b.collected_at), restrictions: str(b.usage_restrictions), finding: str(o.data.observed_problems) },
			missing: businessId && biz.has(businessId) ? missingFacts(b, businessId, people) : [],
			step: str(o.data.next_step) || 'none',
			stepReason: str(o.data.next_step_reason),
			payments: payments ? payments.filter((p) => p.opportunity === o.id) : null,
			unverified: payments !== null && CUSTOMER.includes(stage) && !payments.some((p) => p.opportunity === o.id),
			valueRial: CUSTOMER.includes(stage) ? (num(o.data.won_value_rial) ?? num(o.data.estimated_value_rial)) : num(o.data.estimated_value_rial)
		};
	});
}

/** Yeh, kaf and digits folded, so a search typed either way matches. */
export function fold(s: string): string {
	return s
		.toLowerCase()
		.replace(/[يى]/g, 'ی')
		.replace(/ك/g, 'ک')
		.replace(/[۰-۹]/g, (d) => String(d.charCodeAt(0) - 0x06f0))
		.replace(/[٠-٩]/g, (d) => String(d.charCodeAt(0) - 0x0660))
		.replace(/\u200c/g, ' ')
		.trim();
}

export function matches(d: Deal, f: Filters): boolean {
	if (f.stage && d.stage !== f.stage) return false;
	if (f.city && d.city !== f.city) return false;
	if (f.category && d.category !== f.category) return false;
	if (f.dueOnly && !d.due) return false;
	if (f.gapsOnly && !missingOwnerOrAction(d)) return false;
	const q = fold(f.query);
	if (!q) return true;
	const digits = q.replace(/\D/g, '');
	if (digits.length >= 3 && d.phone.replace(/\D/g, '').includes(digits)) return true;
	return [d.business, d.title, d.city, d.owner, d.nextAction].some((v) => fold(v).includes(q));
}

/**
 * The order a seller works in: overdue first, then today's, then by stage, and
 * inside a stage the sooner follow-up first (a deal with none comes last).
 */
export function sortDeals(list: Deal[]): Deal[] {
	const dueRank = (d: Deal) => (d.due === 'overdue' ? 0 : d.due === 'today' ? 1 : 2);
	return [...list].sort(
		(a, b) =>
			dueRank(a) - dueRank(b) ||
			STAGES.indexOf(a.stage) - STAGES.indexOf(b.stage) ||
			(a.followUp || '9').localeCompare(b.followUp || '9') ||
			(a.business || a.title).localeCompare(b.business || b.title, 'fa')
	);
}

/** How many deals sit in each stage. */
export function stageCounts(list: Deal[]): Record<Stage, number> {
	const out = Object.fromEntries(STAGES.map((s) => [s, 0])) as Record<Stage, number>;
	for (const d of list) out[d.stage]++;
	return out;
}

/** The distinct non-empty values of a field, sorted for Persian. */
export function distinct(list: Deal[], field: 'city' | 'category'): string[] {
	return [...new Set(list.map((d) => d[field]).filter(Boolean))].sort((a, b) => a.localeCompare(b, 'fa'));
}

/** What the row dialog lets a seller change. */
export interface RowEdit {
	stage: Stage;
	/** `YYYY-MM-DD` in the site's timezone, or null for no follow-up. */
	day: string | null;
	lostReason: string;
	owner: string;
	nextAction: string;
	source: string;
}

/** A chosen step as the command takes it, or null when the dialog left it as it was. */
export function stepChange(d: Deal, step: string, reason: string): { step: string; reason: string } | null {
	const why = step === 'not_suitable' ? reason.trim() : '';
	return step === d.step && why === (d.step === 'not_suitable' ? d.stepReason : '') ? null : { step, reason: why };
}

/** The dialog's starting values for a deal. */
export function editOf(d: Deal, tz: string): RowEdit {
	const at = d.followUp ? new Date(d.followUp) : null;
	return {
		stage: d.stage,
		day: at && !Number.isNaN(at.getTime()) ? dayIn(at, tz) : null,
		lostReason: typeof d.row.data.lost_reason === 'string' ? d.row.data.lost_reason : '',
		owner: d.owner,
		nextAction: d.nextAction,
		source: d.source
	};
}

/** A lost deal needs its reason; nothing else is required. */
export const editValid = (e: RowEdit): boolean => e.stage !== 'lost' || e.lostReason.trim() !== '';

/**
 * The record's new data, or null when the edit changes nothing. Every other
 * field is kept; a follow-up whose day did not change keeps its hour, a new
 * day is set to 09:00 in the site's timezone.
 */
export function applyEdit(d: Deal, e: RowEdit, tz: string): Record<string, unknown> | null {
	const before = editOf(d, tz);
	const reason = e.stage === 'lost' ? e.lostReason.trim() : before.lostReason;
	const owner = e.owner.trim();
	const nextAction = e.nextAction.trim();
	if (e.stage === before.stage && e.day === before.day && reason === before.lostReason && owner === before.owner && nextAction === before.nextAction && e.source === before.source)
		return null;
	const data: Record<string, unknown> = { ...d.row.data, stage: e.stage, lost_reason: reason };
	// Written only when changed, so a site whose deal has no such field yet is not sent one.
	if (owner !== before.owner) data.owner = owner;
	if (nextAction !== before.nextAction) data.next_action = nextAction;
	if (e.source !== before.source) data.acquisition_source = e.source;
	if (e.day !== before.day) data.next_follow_up = e.day ? toUtc({ day: e.day, hour: 9, minute: 0 }, tz) : null;
	return data;
}

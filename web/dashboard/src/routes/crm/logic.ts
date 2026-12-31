/**
 * CRM v1, the browser side's pure logic (no I/O): the import CSV contract,
 * the duplicate rule, the pipeline's stages and today's follow-ups.
 * Spec: business/2026-12-10-crm-v1.md; CSV contract fixed by lead-scout (#155).
 */

import { parseNumber } from '$lib/components/digits';
import { CRM } from './messages';

/** The import header, exactly (lead-scout's `CSV_COLUMNS`). */
export const CSV_COLUMNS = [
	'name',
	'category',
	'city',
	'district',
	'address',
	'website',
	'phone',
	'source',
	'source_ref',
	'collected_at',
	'verification',
	'usage_restrictions',
	'notes',
	'contact_name',
	'contact_role',
	'contact_phone',
	'contact_email',
	'contact_source',
	'contact_consent'
] as const;
/** The business columns alone are also accepted (contact columns are optional). */
export const BUSINESS_COLUMNS = CSV_COLUMNS.slice(0, 13);

export type CsvRow = Record<(typeof CSV_COLUMNS)[number], string>;

/** RFC 4180: quoted fields, doubled quotes, CRLF or LF; a leading BOM is dropped. */
export function parseCsv(text: string): string[][] {
	if (text.charCodeAt(0) === 0xfeff) text = text.slice(1);
	const out: string[][] = [];
	let row: string[] = [];
	let field = '';
	let quoted = false;
	for (let i = 0; i < text.length; i++) {
		const ch = text[i];
		if (quoted) {
			if (ch === '"') {
				if (text[i + 1] === '"') {
					field += '"';
					i++;
				} else quoted = false;
			} else field += ch;
		} else if (ch === '"') quoted = true;
		else if (ch === ',') {
			row.push(field);
			field = '';
		} else if (ch === '\n' || ch === '\r') {
			if (ch === '\r' && text[i + 1] === '\n') i++;
			row.push(field);
			out.push(row);
			row = [];
			field = '';
		} else field += ch;
	}
	if (field !== '' || row.length) {
		row.push(field);
		out.push(row);
	}
	return out.filter((r) => !(r.length === 1 && r[0] === ''));
}

/** Undo the exporter's formula escape: one leading `'`, once. */
export const unescapeCell = (v: string) => (v.startsWith("'") ? v.slice(1) : v);

export type ParseResult = { ok: true; rows: CsvRow[] } | { ok: false; error: 'empty' | 'header'; got?: string[] };

/** The rows of an import file; the header must be exactly the contract's (with or without the contact columns). */
export function readImport(text: string): ParseResult {
	const table = parseCsv(text);
	if (!table.length) return { ok: false, error: 'empty' };
	const header = table[0].map((h) => h.trim());
	const full = header.join(',') === CSV_COLUMNS.join(',');
	const bare = header.join(',') === BUSINESS_COLUMNS.join(',');
	if (!full && !bare) return { ok: false, error: 'header', got: header };
	const rows = table.slice(1).map((cells) => {
		const r = {} as CsvRow;
		CSV_COLUMNS.forEach((c, i) => (r[c] = unescapeCell((cells[i] ?? '').trim())));
		return r;
	});
	return { ok: true, rows };
}

/** Persian/Arabic letter variants and spacing folded, for name comparison. */
export function foldName(s: string): string {
	return s
		.replace(/[يى]/g, 'ی')
		.replace(/ك/g, 'ک')
		.replace(/[\u200c\u064b-\u065f]/g, ' ')
		.replace(/\s+/g, ' ')
		.trim()
		.toLowerCase();
}

/**
 * The name part of the name+city key, as lead-scout builds it: spacing,
 * ZWNJ, punctuation, a leading «مطب/کلینیک/درمانگاه» and the words
 * «دندان‌پزشکی/دکتر» removed, so «مطب دکتر الف (ریشه)» and «دکتر الف - ریشه» match.
 */
export function nameKey(s: string): string {
	return foldName(s)
		.replace(/[\s\-_.()،,:«»"'|]+/g, '')
		.replace(/^(مطب|کلینیک|درمانگاه)/, '')
		.replace(/(دندانپزشکی|دندانپزشک|دندان)/g, '')
		.replace(/دکتر/g, '');
}

/** Digits only (Persian digits folded), the last 10: `+98 71 3628 2628` and `071-36282628` match. */
export function foldPhone(s: string): string {
	const d = s
		.replace(/[۰-۹]/g, (c) => String(c.charCodeAt(0) - 0x06f0))
		.replace(/[٠-٩]/g, (c) => String(c.charCodeAt(0) - 0x0660))
		.replace(/\D/g, '');
	return d.length >= 7 ? d.slice(-10) : '';
}

/** Hosts that are social profiles, not a business's own website. */
const SOCIAL = ['instagram.com', 'facebook.com', 't.me', 'telegram.me', 'wa.me', 'whatsapp.com', 'linkedin.com', 'x.com', 'twitter.com', 'eitaa.com', 'rubika.ir', 'ble.ir', 'aparat.com'];

/** The website's host without `www.`; empty for no site or a social profile. */
export function domainOf(url: string): string {
	if (!url) return '';
	try {
		const host = new URL(/^[a-z]+:\/\//i.test(url) ? url : `https://${url}`).hostname.toLowerCase().replace(/^www\./, '');
		return SOCIAL.some((s) => host === s || host.endsWith(`.${s}`)) ? '' : host;
	} catch {
		return '';
	}
}

/** What a business row is compared on. */
export interface BusinessKeys {
	label: string;
	source_ref: string;
	phone: string;
	domain: string;
	nameCity: string;
}

export function keysOf(b: { name?: unknown; city?: unknown; phone?: unknown; website?: unknown; source_ref?: unknown }, label?: string): BusinessKeys {
	const s = (v: unknown) => (typeof v === 'string' ? v : '');
	const name = nameKey(s(b.name));
	return {
		label: label ?? s(b.name),
		source_ref: s(b.source_ref).trim(),
		phone: foldPhone(s(b.phone)),
		domain: domainOf(s(b.website)),
		nameCity: name ? `${name}|${foldName(s(b.city))}` : ''
	};
}

export type MatchReason = 'phone' | 'domain' | 'name_city';

export type Verdict =
	/** Same stable source id: skipped and reported. */
	| { kind: 'certain'; of: string }
	/** Shared phone, domain or name+city: a person decides; never merged. */
	| { kind: 'possible'; matches: { of: string; reasons: MatchReason[] }[] }
	| { kind: 'invalid'; reason: 'no_name' }
	| { kind: 'new' };

/**
 * The duplicate rule, for each file row against what is already stored and
 * the rows above it in the file. Only the same `source_ref` is certain.
 */
export function classify(rows: CsvRow[], existing: BusinessKeys[]): Verdict[] {
	const seen: BusinessKeys[] = [...existing];
	return rows.map((r, i) => {
		if (!r.name) return { kind: 'invalid', reason: 'no_name' };
		const k = keysOf(r, r.name);
		const prior = seen.slice();
		seen.push({ ...k, label: `${r.name} (${CRM.colRow} ${i + 1})` });
		if (k.source_ref) {
			const same = prior.find((p) => p.source_ref === k.source_ref);
			if (same) return { kind: 'certain', of: same.label };
		}
		const matches = prior
			.map((p) => {
				const reasons: MatchReason[] = [];
				if (k.phone && p.phone === k.phone) reasons.push('phone');
				if (k.domain && p.domain === k.domain) reasons.push('domain');
				if (k.nameCity && p.nameCity === k.nameCity) reasons.push('name_city');
				return { of: p.label, reasons };
			})
			.filter((m) => m.reasons.length > 0);
		return matches.length ? { kind: 'possible', matches } : { kind: 'new' };
	});
}

const SOURCES = ['osm', 'directory', 'website', 'manual', 'import'];
const VERIFICATIONS = ['unverified', 'verified', 'rejected'];

/** A file row as `crm_business` data; unknown enum values fall back (source → import). */
export function businessData(r: CsvRow): Record<string, unknown> {
	const at = r.collected_at && !Number.isNaN(Date.parse(r.collected_at)) ? new Date(r.collected_at).toISOString() : null;
	return {
		name: r.name,
		category: r.category,
		city: r.city,
		district: r.district,
		address: r.address,
		website: r.website,
		phone: r.phone,
		source: SOURCES.includes(r.source) ? r.source : 'import',
		source_ref: r.source_ref,
		collected_at: at,
		verification: VERIFICATIONS.includes(r.verification) ? r.verification : 'unverified',
		usage_restrictions: r.usage_restrictions,
		notes: r.notes
	};
}

/** The optional contact on a row, as `crm_contact` data (without `business`); null when there is none. */
export function contactData(r: CsvRow): Record<string, unknown> | null {
	if (!r.contact_name) return null;
	return {
		name: r.contact_name,
		role: r.contact_role,
		phone: r.contact_phone || null,
		email: r.contact_email || null,
		how_obtained: r.contact_source,
		consent_note: r.contact_consent
	};
}

/** Counts for the dry-run report. */
export function summarize(verdicts: Verdict[]) {
	const n = { total: verdicts.length, new: 0, certain: 0, possible: 0, invalid: 0 };
	for (const v of verdicts) n[v.kind]++;
	return n;
}

/** The pipeline's stages, in order (the server's `Stage` enum). */
/**
 * Every stage a deal can hold, in the order a deal usually moves: the
 * founder's fourteen (the CRM module's `Stage`) and, in their old places, the
 * two legacy stages. A deal may move to any stage from any stage.
 */
export const STAGES = [
	'discovered',
	'qualified',
	'demo_prepared',
	'ready_for_contact',
	'contacted',
	'responded',
	'meeting',
	'demo',
	'proposal',
	'negotiation',
	'won',
	'payment_received',
	'onboarding',
	'delivered',
	'active',
	'lost'
] as const;
export type Stage = (typeof STAGES)[number];
/** Closed stages: no follow-up is due on them. */
export const CLOSED: Stage[] = ['won', 'lost'];
/**
 * Stages from before the fourteen (the module's `LEGACY_STAGES`): `demo` meant
 * a product demo after a meeting, `won` a closed contract. A record that holds
 * one keeps it and shows its old label; no new move may choose it.
 */
export const LEGACY: Stage[] = ['demo', 'won'];
/** The fourteen stages a move may choose. */
export const OFFERED: Stage[] = STAGES.filter((s) => s !== 'demo' && s !== 'won');
/** Stages of a deal that became a customer. Being in one is not proof of payment. */
export const CUSTOMER: Stage[] = ['won', 'payment_received', 'onboarding', 'delivered', 'active'];

/** The stages to show: the fourteen, and a legacy one only where a record holds it. */
export function shownStages(count: (s: Stage) => number): Stage[] {
	return STAGES.filter((s) => !LEGACY.includes(s) || count(s) > 0);
}

/** A stage's label, with the legacy mark on the two old ones. */
export function stageLabel(labels: Record<string, string>, s: string, legacyMark: string): string {
	const label = labels[s] ?? s;
	return LEGACY.includes(s as Stage) ? `${label} (${legacyMark})` : label;
}

/** What a deal's stage picker offers: the fourteen, plus the deal's own stage when it is a legacy one. */
export function stageChoices(labels: Record<string, string>, current: string, legacyMark: string): { value: string; label: string }[] {
	return STAGES.filter((s) => !LEGACY.includes(s) || s === current).map((s) => ({ value: s, label: stageLabel(labels, s, legacyMark) }));
}

/** `YYYY-MM-DD` of an instant in `tz`. */
export function dayIn(d: Date, tz: string): string {
	return new Intl.DateTimeFormat('en-CA', { timeZone: tz, year: 'numeric', month: '2-digit', day: '2-digit' }).format(d);
}

export interface OppRow {
	id: string;
	version: number;
	data: Record<string, unknown>;
}

/** Open opportunities whose next follow-up falls today or earlier (in `tz`), oldest first. */
export function dueFollowUps<T extends OppRow>(opps: T[], now: Date, tz: string): T[] {
	const today = dayIn(now, tz);
	return opps
		.filter((o) => {
			const at = o.data.next_follow_up;
			if (typeof at !== 'string' || !at || CLOSED.includes(o.data.stage as Stage)) return false;
			const d = new Date(at);
			return !Number.isNaN(d.getTime()) && dayIn(d, tz) <= today;
		})
		.sort((a, b) => String(a.data.next_follow_up).localeCompare(String(b.data.next_follow_up)));
}

/** Ids of opportunities that have a draft still waiting for approval. */
export function openDraftOpportunities(drafts: { data: Record<string, unknown> }[]): Set<string> {
	const out = new Set<string>();
	for (const d of drafts) if (d.data.state === 'draft' && typeof d.data.opportunity === 'string') out.add(d.data.opportunity);
	return out;
}

/** Whether a follow-up day is before today (overdue) rather than today. A time that cannot be read is neither. */
export function isOverdue(at: string, now: Date, tz: string): boolean {
	const d = new Date(at);
	return !Number.isNaN(d.getTime()) && dayIn(d, tz) < dayIn(now, tz);
}

/** Opportunities grouped by stage, in stage order; an unknown stage counts as discovered. */
export function byStage<T extends OppRow>(opps: T[]): Record<Stage, T[]> {
	const out = Object.fromEntries(STAGES.map((s) => [s, [] as T[]])) as Record<Stage, T[]>;
	for (const o of opps) {
		const s = STAGES.includes(o.data.stage as Stage) ? (o.data.stage as Stage) : 'discovered';
		out[s].push(o);
	}
	return out;
}

/** A loaded entity row, as far as the funnel needs it. */
export interface Row {
	id: string;
	data: Record<string, unknown>;
}

export interface Funnel {
	found: number;
	scored: number;
	stages: Record<Stage, number>;
	outreach: number;
	replies: number;
	linksOpened: number;
	won: number;
}

const str = (v: unknown) => (typeof v === 'string' ? v : '');

/** Distinct opportunity ids having at least one activity of `kind`. */
function distinctOpps(activities: Row[], kind: string): number {
	const ids = new Set<string>();
	for (const a of activities) {
		if (a.data.kind !== kind) continue;
		const id = str(a.data.opportunity);
		if (id) ids.add(id);
	}
	return ids.size;
}

/** The revenue funnel: found, scored, per-stage, outreach, replies, opened links, won. */
export function funnel(businesses: Row[], opps: Row[], activities: Row[]): Funnel {
	const grouped = byStage(opps.map((o) => ({ ...o, version: 0 })));
	const stages = Object.fromEntries(STAGES.map((s) => [s, grouped[s].length])) as Record<Stage, number>;
	return {
		found: businesses.length,
		scored: businesses.filter((b) => typeof b.data.score === 'number' && Number.isFinite(b.data.score)).length,
		stages,
		outreach: distinctOpps(activities, 'outreach_sent'),
		replies: distinctOpps(activities, 'reply'),
		linksOpened: distinctOpps(activities, 'link_opened'),
		won: stages.won
	};
}

export interface AssetStat {
	tag: string;
	title: string;
	sent: number;
	replies: number;
	opened: number;
}

/** Per growth-asset tag: sends, replies and opens; most replies first, then most sent, then tag. */
export function assetStats(activities: Row[], assets: Row[]): AssetStat[] {
	const titles = new Map(assets.map((a) => [str(a.data.tag), str(a.data.title)]));
	const by = new Map<string, AssetStat>();
	for (const a of activities) {
		const tag = str(a.data.asset_tag);
		const kind = a.data.kind;
		if (!tag || (kind !== 'outreach_sent' && kind !== 'reply' && kind !== 'link_opened')) continue;
		let s = by.get(tag);
		if (!s) by.set(tag, (s = { tag, title: titles.get(tag) || tag, sent: 0, replies: 0, opened: 0 }));
		if (kind === 'outreach_sent') s.sent++;
		else if (kind === 'reply') s.replies++;
		else s.opened++;
	}
	return [...by.values()].sort((x, y) => y.replies - x.replies || y.sent - x.sent || x.tag.localeCompare(y.tag));
}

/** Stages where a deal can still be closed by hand: not won, lost or onboarding. */
export const canCloseDeal = (stage: string): boolean => stage !== 'lost' && !CUSTOMER.includes(stage as Stage);

/** The largest contract amount accepted, in rials. */
export const MAX_RIAL = 9e15;

/**
 * The «قرارداد بستیم» amount: toman as typed (any digit script) to rials
 * (ADR 0003). Empty means no amount (`undefined`); a negative, fractional,
 * unreadable or absurdly large (over [`MAX_RIAL`]) value is `null`.
 */
export function tomanToRial(text: string): number | undefined | null {
	if (!text.trim()) return undefined;
	const n = parseNumber(text);
	if (n === null || n < 0 || !Number.isInteger(n)) return null;
	const rial = n * 10;
	// A typo of many digits, not a deal: past the cap, or past what a
	// double holds exactly, it would be stored wrong.
	if (!Number.isSafeInteger(rial) || rial > MAX_RIAL) return null;
	return rial;
}

/** The typed toman amount grouped, to be read back beside the field; '' while it is not a number above zero. */
export function tomanEcho(amountToman: string): string {
	const rial = tomanToRial(amountToman);
	return rial ? (rial / 10).toLocaleString('en-US').replace(/,/g, '٬') : '';
}

/**
 * What a payment form holds: nothing typed, an unfinished entry, or evidence
 * ready to record (amount typed in toman, sent in rials).
 */
export function paymentOf(
	amountToman: string,
	day: string | null,
	reference: string
): 'empty' | 'partial' | { amount_rial: number; paid_on: string; reference: string } {
	if (!amountToman.trim() && !day && !reference.trim()) return 'empty';
	const rial = tomanToRial(amountToman);
	if (!rial || !day || !reference.trim()) return 'partial';
	return { amount_rial: rial, paid_on: day, reference: reference.trim() };
}

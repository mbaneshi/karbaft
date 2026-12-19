import { CRM } from '../messages';
import type { OutreachSettings } from '$lib/api/crm';

/** Persian copy for a refusal or error code; an honest fallback for one we do not know. */
export const refusalMessage = (code: string): string => CRM.refusals[code] ?? CRM.refusalUnknown(code);

export const stateLabel = (state: string): string => CRM.states[state] ?? state;

export const channelLabel = (channel: string): string => CRM.channels[channel] ?? channel;

/** The queue shows what waits for the founder (draft, approved) and what is in flight or failed. */
const VISIBLE = ['draft', 'approved', 'queued', 'failed'];
export const visibleInQueue = (state: string): boolean => VISIBLE.includes(state);

/**
 * The marker the pulse puts at the start of a follow-up draft's `reason`.
 * Twin of the constant in crates/modules/crm/src/pulse.rs; keep them equal.
 * A rejection keeps it as a prefix («پیگیری خودکار: <reason>»).
 */
export const FOLLOWUP_REASON = 'پیگیری خودکار';
export const isFollowUp = (reason: unknown): boolean => typeof reason === 'string' && reason.startsWith(FOLLOWUP_REASON);

/**
 * The marker the pulse puts at the start of a referral-ask draft's `reason`.
 * Twin of `REFERRAL_REASON` in crates/modules/crm/src/pulse.rs; keep them equal.
 * A rejection keeps it as a prefix («درخواست معرفی: <reason>»). A draft is
 * never both a follow-up and a referral: the two markers differ at the start.
 */
export const REFERRAL_REASON = 'درخواست معرفی';
export const isReferral = (reason: unknown): boolean => typeof reason === 'string' && reason.startsWith(REFERRAL_REASON);

/** Same shape the server accepts: empty, or 3 to 40 of a-z, 0-9, '-' and not starting with '-'. */
export const followupTagOk = (t: string): boolean => t === '' || /^[a-z0-9][a-z0-9-]{2,39}$/.test(t);

/** Still needs the founder's hand: a draft to approve, or a manual send to record. */
export const waitsForFounder = (state: string): boolean => state === 'draft' || state === 'approved';

/**
 * The stored defaults of `OutreachSettings`, shown when no row exists yet.
 * Mirrors `load_settings` in crates/modules/crm/src/lib.rs, which is the truth.
 */
export const DEFAULT_SETTINGS: OutreachSettings = {
	cold_sms_enabled: false,
	optout_line: '',
	daily_cap: 20,
	quiet_from_hour: 21,
	quiet_to_hour: 9,
	timezone: 'Asia/Tehran',
	recontact_days: 14,
	link_base: '',
	pulse_enabled: false,
	followup_asset_tag: '',
	max_followups: 2,
	stale_days: 30,
	referral_asset_tag: '',
	referral_after_days: 30
};

/** Only the fields that changed; numbers are compared as numbers. */
export function settingsPatch(before: OutreachSettings, after: OutreachSettings): Partial<OutreachSettings> {
	const patch: Record<string, unknown> = {};
	for (const k of Object.keys(DEFAULT_SETTINGS) as (keyof OutreachSettings)[]) {
		if (after[k] !== before[k]) patch[k] = after[k];
	}
	return patch as Partial<OutreachSettings>;
}

/** Newest first: by update time, then id (ids sort by creation). */
export function newestFirst<T extends { id: string; updated_at?: string }>(rows: T[]): T[] {
	return [...rows].sort((a, b) => (b.updated_at ?? '').localeCompare(a.updated_at ?? '') || b.id.localeCompare(a.id));
}

const RANGES: [keyof OutreachSettings, string, number, number][] = [
	['daily_cap', CRM.dailyCap, 1, 1000],
	['quiet_from_hour', CRM.quietFrom, 0, 23],
	['quiet_to_hour', CRM.quietTo, 0, 23],
	['recontact_days', CRM.recontactDays, 0, 365],
	['max_followups', CRM.maxFollowups, 0, 10],
	['stale_days', CRM.staleDays, 1, 365],
	['referral_after_days', CRM.referralAfterDays, 1, 365]
];

/** A Persian error for the first invalid field, or null. A cleared number is invalid. */
export function settingsError(s: OutreachSettings): string | null {
	for (const [k, label, min, max] of RANGES) {
		const v = s[k] as unknown;
		if (typeof v !== 'number' || !Number.isInteger(v) || v < min || v > max) return CRM.settingsBadNumber(label, min, max);
	}
	if (s.quiet_from_hour === s.quiet_to_hour) return CRM.settingsQuietEqual;
	const tz = s.timezone.trim();
	if (!tz || tz.length > 64) return CRM.settingsBadTimezone;
	if (s.optout_line.length > 200) return CRM.settingsLongLine;
	const link = s.link_base.trim();
	if (link && !link.startsWith('https://')) return CRM.settingsBadLink;
	const ftag = s.followup_asset_tag.trim();
	if (!followupTagOk(ftag)) return CRM.settingsBadFollowupTag;
	if (!followupTagOk(s.referral_asset_tag.trim())) return CRM.settingsBadReferralTag;
	if (s.pulse_enabled && !ftag) return CRM.pulseNeedsTag;
	if (s.cold_sms_enabled && !s.optout_line.trim()) return CRM.coldSmsNeedsLine;
	return null;
}

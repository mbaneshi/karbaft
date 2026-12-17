import { CRM } from '../messages';
import type { OutreachSettings } from '$lib/api/crm';

/** Persian copy for a refusal or error code; an honest fallback for one we do not know. */
export const refusalMessage = (code: string): string => CRM.refusals[code] ?? CRM.refusalUnknown(code);

export const stateLabel = (state: string): string => CRM.states[state] ?? state;

export const channelLabel = (channel: string): string => CRM.channels[channel] ?? channel;

/** The queue shows what waits for the founder (draft, approved) and what is in flight or failed. */
const VISIBLE = ['draft', 'approved', 'queued', 'failed'];
export const visibleInQueue = (state: string): boolean => VISIBLE.includes(state);

/** Still needs the founder's hand: a draft to approve, or a manual send to record. */
export const waitsForFounder = (state: string): boolean => state === 'draft' || state === 'approved';

/** The stored defaults of `OutreachSettings`, shown when no row exists yet. */
export const DEFAULT_SETTINGS: OutreachSettings = {
	cold_sms_enabled: false,
	optout_line: '',
	daily_cap: 20,
	quiet_from_hour: 21,
	quiet_to_hour: 9,
	timezone: 'Asia/Tehran',
	recontact_days: 14,
	link_base: ''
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

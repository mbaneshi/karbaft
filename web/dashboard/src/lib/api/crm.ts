import { runCommand } from './commands';

/**
 * `crm.opportunity.attach_demo`: stores the demo address on an opportunity and
 * returns its tracking tag and public path (`/d/<tag>`). Attaching again keeps
 * the tag, so a link already sent stays valid.
 */
export const attachDemo = (opportunity: string, demoUrl: string) =>
	runCommand<{ tag: string; link_path: string }>('crm.opportunity.attach_demo', { opportunity, demo_url: demoUrl });

export type OutreachCheck = { ok: boolean; code?: string; recipient_masked: string | null; channel: string; version: number; body: string; site?: string };
/** A refusal is a normal result of approve, draft and mark_sent, not an error. */
export type Refusable<T> = T | { refused: string };

/** `crm.outreach.check`: read only; the version it returns goes into `approve`. */
export const checkOutreach = (id: string) => runCommand<OutreachCheck>('crm.outreach.check', { id });
export const approveOutreach = (id: string, version: number) =>
	runCommand<Refusable<{ state: string }>>('crm.outreach.approve', { id, version });
export const rejectOutreach = (id: string, reason: string) => runCommand<Refusable<{ state: string }>>('crm.outreach.reject', { id, reason });
export const markSentOutreach = (id: string) => runCommand<Refusable<{ state: string }>>('crm.outreach.mark_sent', { id });
export const logReply = (opportunity: string, stop: boolean) =>
	runCommand<{ id: string; next_follow_up: string; do_not_contact: boolean }>('crm.outreach.log_reply', { opportunity, stop });
/** Call once when the queue opens: turns queued drafts into sent or failed. */
export const reconcileOutreach = () => runCommand<{ sent: number; failed: number }>('crm.outreach.reconcile', {});
export const draftOutreach = (input: { opportunity: string; asset_tag: string; channel: string; contact?: string }) =>
	runCommand<Refusable<{ id: string }>>('crm.outreach.draft', input);
export type OutreachSettings = {
	cold_sms_enabled: boolean;
	optout_line: string;
	daily_cap: number;
	quiet_from_hour: number;
	quiet_to_hour: number;
	timezone: string;
	recontact_days: number;
	link_base: string;
	pulse_enabled: boolean;
	followup_asset_tag: string;
	max_followups: number;
	stale_days: number;
	referral_asset_tag: string;
	referral_after_days: number;
};
export const setOutreachSettings = (patch: Partial<OutreachSettings>) => runCommand<Record<string, unknown>>('crm.outreach.settings_set', patch);

/**
 * `crm.opportunity.mark_won`: closes an open deal by hand. `value_rial` is
 * optional and in rials. A refusal (`already_closed`, `value_negative`) is a
 * normal result, not an error; an unknown id is an error.
 */
export const markWon = (opportunity: string, valueRial?: number) =>
	runCommand<Refusable<{ stage: 'won'; won_at: string }>>('crm.opportunity.mark_won', {
		opportunity,
		...(valueRial === undefined ? {} : { value_rial: valueRial })
	});

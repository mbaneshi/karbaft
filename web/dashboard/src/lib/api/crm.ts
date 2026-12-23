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

/** One verified payment: money collected on a deal, without the voided ones. */
export type Payment = {
	id: number;
	opportunity: string;
	business: string;
	amount_rial: number;
	paid_on: string;
	reference: string;
	verified_by: string;
	verified_at: string;
};
export type PaymentEvidence = { amount_rial: number; paid_on: string; reference: string };

/** One recorded stage change; `from` is null when the deal was created. */
export type StageChange = { opportunity: string; from: string | null; to: string; at: string; actor: string; actor_kind: string };
/** The changes recorded since `since`; nothing before that date was recorded. */
export const stageHistory = () => runCommand<{ since: string; changes: StageChange[] }>('crm.stage_history', {});

export const listPayments = () => runCommand<{ payments: Payment[] }>('crm.payments', {});

/**
 * `crm.payment.record`: whoever runs it vouches for the money; an open deal
 * moves to payment received. A refusal (`deal_lost`, `reference_used`, ...) is
 * a normal result, not an error.
 */
export const recordPayment = (opportunity: string, evidence: PaymentEvidence) =>
	runCommand<Refusable<{ recorded: true; stage: string }>>('crm.payment.record', { opportunity, ...evidence });

export const voidPayment = (id: number, reason: string) =>
	runCommand<Refusable<{ voided: true }>>('crm.payment.void', { id, reason });

/** A person's choice of what to do next on a deal; "not suitable" needs a reason. */
export const setNextStep = (opportunity: string, step: string, reason: string) =>
	runCommand<Refusable<{ step: string }>>('crm.next_step.set', { opportunity, step, reason });

export type ContactWay = 'phone' | 'bale' | 'sms' | 'in_person';

/** The prepared first message of a deal; reads only, sends nothing. */
export const prepareFirstContact = (opportunity: string) =>
	runCommand<Refusable<{ text: string }>>('crm.first_contact.prepare', { opportunity });

/** A person's record that they made the first contact. */
export const markContacted = (opportunity: string, way: ContactWay, text: string, followUp: string) =>
	runCommand<Refusable<{ next_follow_up: string }>>('crm.first_contact.sent', { opportunity, way, text, follow_up: followUp });

/** Starting texts for the first contact, added as drafts to edit. */
export const addStarterTexts = () => runCommand<{ added: number }>('crm.first_contact.starters', {});

export interface Offer {
	id: number;
	state: 'draft' | 'ready' | 'withdrawn' | 'expired' | 'blocked';
	path: string | null;
	valid_until: string | null;
	interested_at: string | null;
	/** When a person last said they sent the link, and who. */
	sent_at: string | null;
	sent_by: string | null;
	what_we_do: string;
	included: string;
	not_included: string;
	price_rial: number;
	payment_terms: string;
	valid_days: number;
	picture: string;
}
export interface OfferDraft {
	opportunity: string;
	what_we_do: string;
	included: string;
	not_included: string;
	price_rial: number;
	payment_terms: string;
	valid_days: number;
	/** Empty, or one of this site's images: `/media/<id>`. */
	picture: string;
}
export const listOffers = (opportunity: string) => runCommand<{ offers: Offer[] }>('crm.offer.list', { opportunity });
export const saveOffer = (draft: OfferDraft) => runCommand<Refusable<{ id: number }>>('crm.offer.save', draft);
export const readyOffer = (id: number) => runCommand<Refusable<{ path: string }>>('crm.offer.ready', { id });
export const withdrawOffer = (id: number) => runCommand('crm.offer.withdraw', { id });
/** A person records that they sent the link; `again` once they were told it had gone. */
export const offerSent = (id: number, way: ContactWay, followUp: string, again: boolean) =>
	runCommand<Refusable<{ next_follow_up: string }>>('crm.offer.sent', { id, way, follow_up: followUp, again });
/** Per deal with an offer: whether it can be sent today, and who last sent one. */
export interface OfferState {
	opportunity: string;
	state: Offer['state'];
	sent_at: string | null;
	sent_by: string | null;
}
export const offerStates = () => runCommand<{ offers: OfferState[] }>('crm.offer.states', {});
/** The draft as its reader will see it. */
export const offerPreview = (id: number) => `/v1/offers/${id}/preview`;

/** The businesses that must not be called or written to, by the server's one rule. */
export const closedBusinesses = () => runCommand<{ businesses: string[] }>('crm.contact.closed', {}).then((r) => r.businesses);

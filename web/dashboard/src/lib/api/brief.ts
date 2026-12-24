import { request } from './core';
import type { Call } from './inbox';

/**
 * `GET /v1/brief`: the morning brief as the dashboard home shows it, owner
 * only. Everything is empty while the brief is switched off.
 */
export type BriefProposal = {
	id: string;
	/** The rule that filed it. */
	kind: 'lead' | 'booking' | 'offer';
	/** What an approval sends it by. */
	channel: 'sms' | 'bale';
	/** A lead: days unanswered. A booking: days until it (0 is today). */
	days: number;
	/** The exact message an approval sends. */
	text: string;
	name: string;
	phone: string;
	/** The outreach rule that would hold it back if approved now. */
	held: string | null;
	approve: Call;
	reject: Call;
};

export type Brief = {
	enabled: boolean;
	/** Whether a channel is set that the brief can leave by. */
	can_leave: boolean;
	/** It cannot, although a mobile is set: the site has no SMS provider. */
	no_provider: boolean;
	/** Everything waiting in the inbox, the proposal included. */
	waiting: number;
	/** What the owner already did with today's proposal. */
	done: 'sent' | 'set_aside' | null;
	/** `path` is from the dashboard's root. */
	lines: { text: string; path: string }[];
	proposal: BriefProposal | null;
};

export const brief = () => request<Brief>('GET', '/v1/brief');

import { runCommand } from './commands';

export type Channel = 'sms' | 'bale';
export type Purpose = 'service' | 'marketing';
/** The real stage of one message; null for one that came in. */
export type Stage = 'queued' | 'sent' | 'delivered' | 'undelivered' | 'unknown' | 'failed' | 'refused';

export interface ThreadItem {
	id: string;
	channel: Channel;
	contact_id: string | null;
	contact_name: string | null;
	/** Masked: never the whole number. */
	address_masked: string;
	state: string;
	unread: number;
	last_at: string | null;
	last_preview_masked: string | null;
}
export interface ThreadMessage {
	id: string;
	direction: 'in' | 'out';
	origin: string;
	body: string;
	at: string;
	stage: Stage | null;
	why: string | null;
	refused: string | null;
}
/** `channels.thread`'s thread: the Rust `ThreadDetail`, field for field. */
export interface ThreadDetail {
	id: string;
	channel: Channel;
	/** Masked as in the list: never the whole number or chat id. */
	address_masked: string;
	state: string;
	unread: number;
	last_in_at: string | null;
	last_out_at: string | null;
}
export interface ThreadView {
	thread: ThreadDetail;
	/** Null when the thread has no contact, its contact is gone or the CRM is off; a contact may have no name. */
	contact: { id: string; name: string | null } | null;
	/** Whether the CRM answers for contacts; off, a missing contact is not a removed one. */
	contacts_on: boolean;
	messages: ThreadMessage[];
}
/** The longest message a person may write, in characters (the CRM's SMS limit). */
export const MAX_BODY_CHARS = 400;
/** What a send or a reply answers: a refusal is a code, not an error. */
export interface SendResult {
	thread_id: string | null;
	message_id: string | null;
	outbox_id: string | null;
	refused: string | null;
}

export const channelsThreads = (input: { state?: string; channel?: Channel; limit?: number } = {}) =>
	runCommand<{ items: ThreadItem[] }>('channels.threads', input);
export const channelsThread = (thread_id: string) => runCommand<ThreadView>('channels.thread', { thread_id });
export const channelsMarkRead = (thread_id: string) => runCommand('channels.mark_read', { thread_id });
export const channelsSend = (input: { contact_id: string; channel: Channel; body: string; purpose: Purpose }) =>
	runCommand<SendResult>('channels.send', input);
export const channelsReply = (thread_id: string, body: string) => runCommand<SendResult>('channels.reply', { thread_id, body });

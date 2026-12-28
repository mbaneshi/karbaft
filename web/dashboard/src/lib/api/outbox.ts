import { request } from './core';
import { runCommand } from './commands';

/** An outgoing message that failed for good (H0-9), or was sent and did not arrive. Never its text. */
export interface OutboxFailure {
	id: string;
	channel: string;
	/** Masked: the last three characters only. */
	recipient: string;
	created_at: string;
	failed_at: string;
	attempts: number;
	/** The provider's error, with personal data replaced (English, for support). */
	error: string | null;
	/** False once retention removed the text, and for one that was sent. */
	retryable: boolean;
	/** A provider sent it and it did not reach the phone; not counted in `total`. */
	undelivered?: boolean;
	/** The provider gave no answer: it may have arrived. Counted in `total`. */
	unknown?: boolean;
	/** Why, as `provider:code`. */
	why?: string | null;
}
export const outboxFailures = (limit = 50) =>
	request<{ items: OutboxFailure[]; total: number; undelivered?: number; waiting: number; waiting_since: string | null }>('GET', `/v1/outbox/failures?limit=${limit}`);
/** Queues a failed message again (`outbox.retry`, owner only). */
export const retryOutbox = (id: string) => runCommand<{ id: string; status: string }>('outbox.retry', { id });

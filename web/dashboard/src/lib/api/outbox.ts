import { request } from './core';
import { runCommand } from './commands';

/** An outgoing message that failed for good (H0-9). Never its text. */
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
	/** False once retention removed the text. */
	retryable: boolean;
	/** Stopped on purpose before it was sent: `error` is the reason, in words. */
	stopped?: boolean;
}
export const outboxFailures = (limit = 50) =>
	request<{ items: OutboxFailure[]; total: number; waiting: number; waiting_since: string | null }>('GET', `/v1/outbox/failures?limit=${limit}`);
/** Queues a failed message again (`outbox.retry`, owner only). */
export const retryOutbox = (id: string) => runCommand<{ id: string; status: string }>('outbox.retry', { id });

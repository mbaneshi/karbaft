import { request } from './core';
import type { Proof } from './proof';

export interface LinkCode {
	code: string;
	expires_at: string;
}
/** An active chat link. The server never sends a token; `external_ref` is the client's opaque id and is not shown. */
export interface BotLink {
	id: number | string;
	created_at: string;
	expires_at: string;
	last_used_at: string | null;
}

/** Issues a single-use link code (shown once). */
export const issueLinkCode = (proof: Proof = {}) => request<LinkCode>('POST', '/v1/bot/link-codes', proof);
export const botLinks = () => request<{ links: BotLink[] }>('GET', '/v1/bot/links');
export const revokeBotLink = (id: number | string) =>
	request<void>('DELETE', `/v1/bot/links/${encodeURIComponent(String(id))}`);

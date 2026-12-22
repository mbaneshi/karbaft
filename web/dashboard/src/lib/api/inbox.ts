import { request } from './core';

/** A call the server built for a decision: posted as is through `runCommand`. */
export type Call = { command: string; input: unknown };

/** One thing waiting for a person's decision (`GET /v1/inbox`). */
export type InboxItem = {
	source: string;
	id: string;
	summary: string;
	created_at: string;
	expires_at: string | null;
	href: string;
	approve: Call | null;
	reject: Call | null;
	detail: Record<string, unknown>;
};

export type InboxView = { items: InboxItem[]; failed: string[] };

export const inbox = () => request<InboxView>('GET', '/v1/inbox');

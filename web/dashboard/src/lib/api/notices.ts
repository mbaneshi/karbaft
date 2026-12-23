import { runCommand } from './commands';

export const NOTICE_EVENTS = ['lead.created', 'shop_request.created', 'booking.created'] as const;

/** One delivery as the address's person sees it. */
export interface Delivery {
	event: string;
	at: string;
	state: 'queued' | 'sent' | 'failed';
	tries: number;
}

/** An address of the signed-in person. Never the secret. */
export interface Notice {
	id: string;
	url: string;
	events: string[];
	created_at: string;
	failed: number;
	/** Why the site switched it off, if it did. */
	off: 'failures' | 'no_access' | null;
	last: Delivery | null;
}

export const notices = () => runCommand<{ notices: Notice[] }>('mcp.notice.list', {});
/** The secret is returned this once and never again. */
export const addNotice = (url: string, events: string[]) =>
	runCommand<{ id: string; secret: string }>('mcp.notice.create', { url, events });
export const testNotice = (id: string) => runCommand<{ queued: boolean }>('mcp.notice.test', { id });
export const removeNotice = (id: string) => runCommand<{ removed: boolean }>('mcp.notice.remove', { id });

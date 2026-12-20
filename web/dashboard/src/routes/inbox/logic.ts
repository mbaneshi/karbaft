import { runCommand } from '$lib/api/commands';
import type { InboxItem } from '$lib/api/inbox';
import { INBOX } from './messages';

export type { InboxItem };

/** The Persian label of a source; a source this screen does not know keeps its own name. */
export const sourceLabel = (source: string): string => INBOX.sources[source] ?? source;

/** The markers a card shows: content from outside, or a page that moved on. */
export const flags = (item: InboxItem): ('untrusted' | 'stale')[] => {
	const out: ('untrusted' | 'stale')[] = [];
	if (item.detail?.provenance === 'untrusted') out.push('untrusted');
	if (item.detail?.stale === true) out.push('stale');
	return out;
};

/** The inbox's own address: an item that points here has no screen of its own to open. */
const OWN_PATH = '/inbox';

/** Whether the card's «باز کردن» link leads somewhere other than this page. */
export const hasOwnScreen = (item: InboxItem): boolean => item.href !== OWN_PATH;

/** Approval needs the item's call, and a stale page change would only be refused. */
export const canApprove = (item: InboxItem): boolean => item.approve !== null && !flags(item).includes('stale');

/** The empty promise is made only when no source failed to answer. */
export const showEmpty = (view: { items: unknown[]; failed: string[] }): boolean => view.items.length === 0 && view.failed.length === 0;

/** Posts the item's own call; an item without that call does nothing. */
export async function decide(item: InboxItem, approve: boolean): Promise<void> {
	const call = approve ? item.approve : item.reject;
	if (!call) return;
	await runCommand(call.command, call.input);
}

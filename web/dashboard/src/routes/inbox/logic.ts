import { runCommand } from '$lib/api/commands';
import type { InboxItem } from '$lib/api/inbox';
import { faDigits } from '$lib/components/digits';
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

/** A card of the follow-up rules: its buttons say what a tap does. */
export const isProactive = (item: InboxItem): boolean => item.source === 'proposal' && item.detail?.origin === 'proactive';

/** The words on a card's two buttons. */
export const buttonLabels = (item: InboxItem): { approve: string; reject: string } =>
	isProactive(item) ? { approve: INBOX.send, reject: INBOX.setAside } : { approve: INBOX.approve, reject: INBOX.reject };

/** The inbox's own address: an item that points here has no screen of its own to open. */
const OWN_PATH = '/inbox';

/** Whether the card's link leads somewhere other than this page. */
export const hasOwnScreen = (item: InboxItem): boolean => item.href !== OWN_PATH;

/**
 * Sources whose card shows all of what an approval does from the list item
 * alone. A page change and a message draft are approved from the inbox too,
 * but through what their own screens use (the change's card, the draft's
 * check): the page decides that, not this list.
 */
export const INLINE_APPROVE: readonly string[] = ['proposal'];

/**
 * Approval from the inbox needs the item's call, a page that has not moved
 * on, a source in `INLINE_APPROVE`, and the input shown on the card (the
 * server leaves it out for a reader who may not run the command).
 */
export const canApprove = (item: InboxItem): boolean =>
	item.approve !== null &&
	!flags(item).includes('stale') &&
	INLINE_APPROVE.includes(item.source) &&
	item.detail?.input !== undefined;

/** Why approving cannot work now. */
export type Blocked = 'expired' | 'module_off' | 'changed';

/** The names of the modules that are off and of their record types: a command starts with one of them. */
export const offNames = (mods: { id: string; enabled: boolean; entities: { type: string }[] }[]): Set<string> =>
	new Set(mods.filter((m) => !m.enabled).flatMap((m) => [m.id, ...m.entities.map((e) => e.type)]));

export function blockedReason(item: InboxItem, off: ReadonlySet<string> = new Set(), now = Date.now()): Blocked | null {
	if (item.source !== 'proposal') return null;
	if (item.expires_at && Date.parse(item.expires_at) <= now) return 'expired';
	const command = item.detail?.command;
	if (typeof command === 'string' && off.has(command.split('.')[0])) return 'module_off';
	return previewOf(item).kind === 'unavailable' ? 'changed' : null;
}

/** Who filed a proposal, in words; '' when the item does not say. */
export function askedBy(item: InboxItem): string {
	const origin = item.source === 'proposal' ? item.detail?.origin : undefined;
	return typeof origin === 'string' ? (INBOX.askers[origin] ?? origin) : '';
}

/** The person who asked, as the server words it (one who has left included); '' when no person did. */
export function askedByName(item: InboxItem): string {
	const name = item.source === 'proposal' ? item.detail?.asked_by : undefined;
	return typeof name === 'string' ? name : '';
}

/** One fact a card shows: its label, its text, and whether the text is code (left to right). */
export type DetailLine = { label: string; text: string; code: boolean; value?: unknown };

const text = (v: unknown): string => (typeof v === 'string' ? v : v === undefined || v === null ? '' : JSON.stringify(v));

/** The channel in plain words; a channel this screen does not know is shown as it is. */
export const channelLabel = (channel: string): string => INBOX.channels[channel] ?? channel;

/** What the card shows of the item's `detail`; a source this screen does not know shows none. */
// A module's own source: the detail lines (the `case` below) could come from its folder, like its name
// (routes/<module>/texts.ts `inboxSources`). The check that runs before approving one (+page.svelte)
// needs a hook into this page's state, so it stays here. What waits for a person belongs to session F's page.
export function detailLines(item: InboxItem): DetailLine[] {
	const d = item.detail ?? {};
	const out: DetailLine[] = [];
	const add = (label: string, v: unknown, code: boolean) => {
		const t = text(v);
		if (t) out.push({ label, text: t, code });
	};
	switch (item.source) {
		case 'proposal':
			add(INBOX.command, d.command, true);
			// The preview table shows what the input changes; the raw input is for a proposal without one.
			if (d.input !== undefined && previewOf(item).kind !== 'changes')
				out.push({ label: INBOX.input, text: '', code: false, value: d.input });
			break;
		case 'changeset':
			add(INBOX.pages, Array.isArray(d.pages) ? d.pages.map(text).join(INBOX.listSep) : '', false);
			break;
		case 'crm_outreach_draft':
			add(INBOX.channel, typeof d.channel === 'string' ? channelLabel(d.channel) : d.channel, false);
			add(INBOX.reason, d.reason, false);
			break;
	}
	return out;
}

/** One field a proposal would change: `undefined` on the side where the field does not exist. */
export type FieldChange = { field: string; before: unknown; after: unknown };

const fieldsOf = (v: unknown): Record<string, unknown> =>
	typeof v === 'object' && v !== null && !Array.isArray(v) ? (v as Record<string, unknown>) : {};

/**
 * The fields that differ between a record before and after: every field of a
 * created record (`before` null), every field of a deleted one (`after`
 * null), and only what differs on an update. Values are compared whole.
 */
export function changedFields(before: unknown, after: unknown): FieldChange[] {
	const b = fieldsOf(before);
	const a = fieldsOf(after);
	const names = [...Object.keys(b), ...Object.keys(a).filter((k) => !(k in b))];
	return names
		.filter((k) => JSON.stringify(b[k]) !== JSON.stringify(a[k]))
		.map((field) => ({ field, before: b[field], after: a[field] }));
}

/** What a proposal's card shows of what approving would do. */
export type Preview =
	| { kind: 'none' }
	| { kind: 'unavailable' }
	| {
			kind: 'changes';
			/** The record type the command names. */
			type: string;
			/** What the command does to the record; '' for a command that is not a generated record write. */
			verb: 'create' | 'update' | 'delete' | '';
			/** True when the stored record was readable, so "nothing differs" really means no change. */
			comparable: boolean;
			/** The id of the record an update or a delete names; none for a create. */
			id: string | null;
			/** The record as it is (or, for a create, as it would be): where its title is read from. */
			record: Record<string, unknown>;
			changes: FieldChange[];
	  };

/**
 * A proposal's preview. No `preview` in its detail: the command offers none.
 * `null`: it cannot be shown now (the input no longer validates, or the
 * record has moved on). Otherwise the fields it changes, with which record
 * it is: the card must say what is changed, not only how.
 */
export function previewOf(item: InboxItem): Preview {
	const d = item.detail ?? {};
	if (item.source !== 'proposal' || !('preview' in d)) return { kind: 'none' };
	const p = d.preview;
	if (typeof p !== 'object' || p === null) return { kind: 'unavailable' };
	const { before, after } = p as { before?: unknown; after?: unknown };
	const [type, action] = typeof d.command === 'string' ? d.command.split('.') : ['', ''];
	const verb = action === 'create' || action === 'update' || action === 'delete' ? action : '';
	const comparable = typeof before === 'object' && before !== null;
	const input = fieldsOf(d.input);
	const id = typeof input.id === 'string' ? input.id : null;
	const record = before === null || before === undefined ? fieldsOf(after) : fieldsOf(before);
	return { kind: 'changes', type, verb, comparable, id, record, changes: changedFields(before, after) };
}

/**
 * The code of the rule that would hold a proposal back if it were approved
 * now (`preview.held`, e.g. the outreach rules), or null. Only a known code:
 * anything else in the field is not a reason to show.
 */
export function heldCode(item: InboxItem): HeldCode | null {
	const p = item.source === 'proposal' ? (item.detail?.preview as { held?: unknown } | null | undefined) : null;
	const code = p?.held;
	return typeof code === 'string' && (HELD_CODES as readonly string[]).includes(code) ? (code as HeldCode) : null;
}

export const HELD_CODES = ['quiet_hours', 'cap_daily', 'do_not_contact', 'optout_missing', 'needs_mobile', 'body_too_long'] as const;
export type HeldCode = (typeof HELD_CODES)[number];

/** The heading's count: a full page from the server may not be all there is. */
export const INBOX_LIMIT = 100;
export const countLabel = (n: number): string => (n >= INBOX_LIMIT ? `${faDigits(INBOX_LIMIT)}+` : faDigits(n));

/** The empty promise is made only when no source failed to answer. */
export const showEmpty = (view: { items: unknown[]; failed: string[] }): boolean => view.items.length === 0 && view.failed.length === 0;

/** Whether a command's answer is a refusal given in the answer itself (`{refused: …}`). */
export const isRefusal = (answer: unknown): boolean =>
	typeof answer === 'object' && answer !== null && !Array.isArray(answer) && 'refused' in answer;

/** Posts the item's own call and returns what the command answered; an item without that call does nothing. */
export async function decide(item: InboxItem, approve: boolean): Promise<unknown> {
	const call = approve ? item.approve : item.reject;
	if (!call) return undefined;
	return runCommand(call.command, call.input);
}

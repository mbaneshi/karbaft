import { runCommand } from '$lib/api/commands';
import { getEntity, updateEntity } from '$lib/api/entities';
import type { Call } from '$lib/door/press';

export interface Planned {
	id: string;
	post_id: string;
	channel: string;
	day: string;
	title: string;
	text: string;
	state: string;
}

export interface Week {
	today: string;
	days: { day: string; items: Planned[] }[];
	missed: Planned[];
	posts: { id: string; title: string; published: boolean }[];
	channel: boolean;
	/** Where a channel send goes; null with no channel set up. */
	handle: string | null;
}

/** The channel that is the site itself, not a messenger. */
export const SITE = 'site';
export const loadWeek = (day: string | null) => runCommand<Week>('content.plan.week', day ? { day } : {});
export const plan = (post_id: string, channel: string, day: string) => runCommand('content.plan.add', { post_id, channel, day });
export const move = (id: string, day: string) => runCommand('content.plan.move', { id, day });
export const cancel = (id: string) => runCommand('content.plan.cancel', { id });

/** `day` (`YYYY-MM-DD`) moved by whole days. */
export function shift(day: string, by: number): string {
	const d = new Date(`${day}T12:00:00Z`);
	d.setUTCDate(d.getUTCDate() + by);
	return d.toISOString().slice(0, 10);
}

/** The posts a channel can take: the website only one that is not on it yet. */
export const choices = (week: Week, channel: string) => week.posts.filter((p) => channel !== 'site' || !p.published);

export const tone = (state: string) =>
	state === 'done' ? 'success' : state === 'planned' ? 'info' : state === 'sending' ? 'neutral' : 'warning';

/** Whether the owner can publish this item now: its day has come and it is not out or on its way. */
export const due = (item: Planned, today: string) =>
	['missed', 'refused', 'unclear'].includes(item.state) || (item.state === 'planned' && item.day <= today);

/** The post as it is now: what the preview shows and the confirm sends. */
export interface Look {
	version: number;
	data: Record<string, unknown>;
	published: boolean;
	/** The message a channel gets: the same as the server builds. */
	text: string;
}

export async function look(postId: string): Promise<Look> {
	const row = await getEntity('post', postId);
	const data = row.data as Record<string, unknown>;
	const text = `${String(data.title ?? '')}\n\n${String(data.body ?? '')}`.trim();
	return { version: row.version, data, published: data.published === true, text };
}

/** The command that sends this post to its channel. */
export const sendCall = (item: Planned, version: number): Call => ({
	name: 'content.post.send',
	// `again` only after an unclear end, which the owner has confirmed by looking.
	input: { post_id: item.post_id, post_version: version, again: item.state === 'unclear' }
});

/**
 * Publishes what was looked at on the website, when it is not there yet (a channel only
 * takes a post that is). A changed post is refused by its version. Gives back the send
 * that is still to be confirmed at the door, or nothing for a website item.
 */
export async function publishNow(item: Planned, seen: Look): Promise<Call | null> {
	let version = seen.version;
	if (!seen.published) {
		version = (await updateEntity('post', item.post_id, { ...seen.data, published: true }, version)).version;
	}
	return item.channel === 'bale' ? sendCall(item, version) : null;
}

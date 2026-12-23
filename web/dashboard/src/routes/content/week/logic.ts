import { runCommand } from '$lib/api/commands';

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
}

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

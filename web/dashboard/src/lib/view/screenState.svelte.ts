import { getContext, setContext } from 'svelte';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { NETWORK_ERROR, Problem } from '$lib/api';
import { problemMessage } from '$lib/messages';

/**
 * What one screen's reads tell the whole screen. With the module off the head
 * keeps its title only, as a module's own pages do. A part whose read was
 * refused (`auth.forbidden`, and nothing else) is not drawn and the screen says so once;
 * with every part refused it is the «no access» page. The reads themselves say
 * it: no list of rights is kept here.
 */
export class ScreenState {
	off = $state(false);
	/** A part that the head's buttons stand on has not arrived: the head keeps its title and line only. */
	held = $state(false);
	/** What a view of this screen answers for a button that asks (`view-action`'s `asks`). */
	answers = new SvelteMap<string, { run: () => void; readonly busy: boolean; readonly off?: boolean }>();
	/** A refused part keeps its place and says so there; the screen says nothing. */
	inPlace = false;
	/** The row as its form last saved or reread it: the head renames with it. */
	saved = $state.raw<{ id: string; version: number; value: Record<string, unknown> }>();
	/** How often a read was asked again: every part that binds it asks anew. */
	again = new SvelteMap<string, number>();
	/** The ids of the parts that read, and of those refused. */
	reading = new SvelteSet<string>();
	refused = new SvelteSet<string>();
	get denied(): boolean {
		return this.refused.size > 0 && this.refused.size === this.reading.size;
	}
}

const KEY = Symbol('screen');

export const provideScreen = (): ScreenState => setContext(KEY, new ScreenState());

export const useScreen = (): ScreenState => getContext<ScreenState>(KEY) ?? new ScreenState();

const codeOf = (e: unknown): string | undefined => (e as { code?: string } | undefined)?.code;

const statusOf = (e: unknown): number | undefined => (e as { status?: number } | undefined)?.status;

/** «No right» is `auth.forbidden`, or a 403 that names no code; another code says something else. */
export const isForbidden = (e: unknown): boolean => {
	const code = codeOf(e);
	return code === undefined ? statusOf(e) === 403 : code === 'auth.forbidden';
};

/** The part is switched off, or not opened for this site. */
export const isOff = (e: unknown): boolean => ['module.disabled', 'data.forbidden'].includes(codeOf(e) ?? '');

/** A route's refusal in its own words, with its code; anything else is the connection. */
export const refusalOf = (e: unknown): Error =>
	Object.assign(new Error(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR), { code: codeOf(e), status: statusOf(e) });

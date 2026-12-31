import { getContext, setContext } from 'svelte';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';

/**
 * What one screen's reads tell the whole screen. With the module off the head
 * keeps its title only, as a module's own pages do. A part whose read was
 * refused (403, and nothing else) is not drawn and the screen says so once;
 * with every part refused it is the «no access» page. The reads themselves say
 * it: no list of rights is kept here.
 */
export class ScreenState {
	off = $state(false);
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

/** The record a screen's head is named by; the frame puts it in the tab's title. */
export const screenTitle = $state<{ name?: string }>({});

const KEY = Symbol('screen');

export const provideScreen = (): ScreenState => setContext(KEY, new ScreenState());

export const useScreen = (): ScreenState => getContext<ScreenState>(KEY) ?? new ScreenState();

/** A failed read's status, where the route answered one. */
export const statusOf = (e: unknown): number | undefined => (e as { status?: number } | undefined)?.status;

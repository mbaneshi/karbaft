import { getContext, setContext } from 'svelte';

/**
 * What one screen's reads tell its head: with the module off the head keeps
 * its title only, as a module's own pages do.
 */
export interface ScreenState {
	off: boolean;
	/** The row as its form last saved or reread it: the head renames with it. */
	saved?: { id: string; value: Record<string, unknown> };
}

/** The record a screen's head is named by; the frame puts it in the tab's title. */
export const screenTitle = $state<{ name?: string }>({});

const KEY = Symbol('screen');

export function provideScreen(): ScreenState {
	const s = $state<ScreenState>({ off: false });
	return setContext(KEY, s);
}

export const useScreen = (): ScreenState => getContext<ScreenState>(KEY) ?? { off: false };

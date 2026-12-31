import { getContext, setContext } from 'svelte';

/**
 * What one screen's reads tell its head: with the module off the head keeps
 * its title only, as a module's own pages do.
 */
export interface ScreenState {
	off: boolean;
}

const KEY = Symbol('screen');

export function provideScreen(): ScreenState {
	const s = $state<ScreenState>({ off: false });
	return setContext(KEY, s);
}

export const useScreen = (): ScreenState => getContext<ScreenState>(KEY) ?? { off: false };

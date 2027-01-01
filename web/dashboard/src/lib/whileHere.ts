import { onDestroy } from 'svelte';
import { goto } from '$app/navigation';

/**
 * Going on after a write ("created: to the list"), for as long as the person is still on the page that sent it.
 * On a slow line they may have left meanwhile; the answer must not pull them back. Called while the component
 * is set up; what it returns is used like `goto`.
 */
export function whileHere(): (path: string) => Promise<void> {
	let here = true;
	onDestroy(() => (here = false));
	return async (path) => {
		if (here) await goto(path);
	};
}

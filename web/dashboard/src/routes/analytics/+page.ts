import { redirect } from '@sveltejs/kit';
import { base } from '$app/paths';

/**
 * The old analytics screen (views per day, top pages and referrers) is
 * covered by Bazdid's overview, pages and sources; old links land there.
 */
export function load() {
	redirect(307, `${base}/bazdid`);
}

import { base } from '$app/paths';
import { writable } from 'svelte/store';

/** The site's brand as written in Persian; empty until known, and on a site with no brand. */
export const brandName = writable('');

/** The server writes the brand into the dashboard's own app manifest; a site with no brand has no `short_name`. */
export async function loadBrandName() {
	try {
		const manifest = await (await fetch(`${base}/manifest.webmanifest`)).json();
		brandName.set(manifest.short_name ?? '');
	} catch {
		// the guide reads without a name
	}
}

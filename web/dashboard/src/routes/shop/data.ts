/** The shop screens' I/O: all through the generic entity API (every write is a command, so it is audited). */
import { listEntities } from '$lib/api/entities';
import { modules } from '$lib/api/modules';
import { usable } from '$lib/moduleState';
import type { EntityInfo, EntityRow } from '$lib/types';

/** The shop's entity types when the module is on for this site; null when it is off or absent. */
export async function shopInfo(): Promise<Record<string, EntityInfo> | null> {
	const shop = (await modules()).find((m) => usable(m) && m.entities.some((e) => e.type === 'shop_product'));
	return shop ? Object.fromEntries(shop.entities.map((e) => [e.type, e])) : null;
}

export const PAGE = 200;
/** At most this many pages are fetched for one view (1,000 rows): past that, the owner searches. */
export const MAX_PAGES = 5;

export interface Listing {
	items: EntityRow[];
	/** `{id: title}` of the rows the items refer to (a product's category, a request's product). */
	refTitles: Record<string, string>;
	/** True when rows were left out because the cap was reached. */
	capped: boolean;
}

/** The rows of a type that match `q` (the server's search), newest first, in pages of `PAGE`. */
export async function listUpTo(type: string, q = '', maxPages = MAX_PAGES): Promise<Listing> {
	const items: EntityRow[] = [];
	const refTitles: Record<string, string> = {};
	let after: string | undefined;
	for (let page = 0; page < maxPages; page++) {
		const res = await listEntities(type, { q: q || undefined, after, limit: PAGE });
		items.push(...res.items);
		Object.assign(refTitles, res.ref_titles ?? {});
		if (!res.next) return { items, refTitles, capped: false };
		after = res.next;
	}
	return { items, refTitles, capped: true };
}

/** The order screens' reads, through the generic entity API. */
import { listEntities } from '$lib/api/entities';
import { Problem } from '$lib/api';
import type { EntityRow } from '$lib/types';
import { PAGE } from './data';

/**
 * The payment claims of one order, newest first. The list is newest first
 * and no claim is older than its order, so reading stops at the order's own
 * time.
 */
export async function claimsOf(order: string, placedAt: string): Promise<EntityRow[]> {
	const found: EntityRow[] = [];
	const since = Date.parse(placedAt) || 0;
	let after: string | undefined;
	do {
		const res = await listEntities('shop_payment_claim', { after, limit: PAGE });
		found.push(...res.items.filter((c) => c.data.order === order));
		const last = Date.parse(String(res.items.at(-1)?.data.said_at ?? ''));
		after = since && last < since ? undefined : (res.next ?? undefined);
	} while (after);
	return found;
}

/** Why a read gave nothing, when the reason is the site's setup or the person's permissions. */
export function refusal(e: unknown): 'forbidden' | 'off' | null {
	if (!(e instanceof Problem)) return null;
	if (e.status === 403) return 'forbidden';
	return e.code === 'module.disabled' || (e.status === 404 && e.code === 'entity.not_found') ? 'off' : null;
}

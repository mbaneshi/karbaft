import { listEntities } from '$lib/api/entities';
import type { EntityInfo, ModuleInfo } from '$lib/types';
import { withSiteHints } from './switchHints';

/**
 * The booking records' form: under each empty override, what it inherits from the site's
 * switches. Other entities, and other modules' entities, come back as they are.
 */
export async function decorateEntity(found: EntityInfo, mods: ModuleInfo[]): Promise<EntityInfo> {
	const mine = (found.type === 'service' || found.type === 'provider') && mods.some((m) => m.id === 'appointments' && m.entities.includes(found));
	if (!mine) return found;
	const site = await listEntities('booking_settings', { limit: 1 }).then((r) => r.items[0]?.data ?? {}, () => ({}));
	return { ...found, schema: withSiteHints(found.schema, site) };
}

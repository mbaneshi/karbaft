/** CRM v1: the screens' I/O, all through the generic entity API (every write is a command, so it is audited). */
import { listEntities } from '$lib/api/entities';
import { modules } from '$lib/api/modules';
import { usable } from '$lib/moduleState';
import type { EntityInfo, EntityRow } from '$lib/types';
import { DEFAULT_TZ, knownTz } from '$lib/widgets/datetime';

/** Every row of a type (pages of 200), with the titles of what they reference. */
export async function listAll(type: string): Promise<{ items: EntityRow[]; refTitles: Record<string, string> }> {
	const items: EntityRow[] = [];
	const refTitles: Record<string, string> = {};
	let after: string | undefined;
	for (;;) {
		const page = await listEntities(type, { after, limit: 200 });
		items.push(...page.items);
		Object.assign(refTitles, page.ref_titles ?? {});
		if (!page.next) break;
		after = page.next;
	}
	return { items, refTitles };
}

/** The CRM's entity types when the module is enabled; null when it is off or absent. */
export async function crmInfo(): Promise<Record<string, EntityInfo> | null> {
	const mods = await modules();
	const crm = mods.find((m) => m.id === 'crm' && usable(m));
	if (!crm) return null;
	return Object.fromEntries(crm.entities.map((e) => [e.type, e]));
}

/** Persian labels of an enum field, keyed by value. */
export function enumLabels(info: EntityInfo | undefined, field: string): Record<string, string> {
	const f = info?.schema.properties?.[field] as { enum?: string[]; 'x-labels'?: string[] } | undefined;
	return Object.fromEntries((f?.enum ?? []).map((v, i) => [v, f?.['x-labels']?.[i] ?? v]));
}

/** The site's timezone, as the server stamps it on date-time fields. */
export function siteTz(info: EntityInfo | undefined): string {
	const f = info?.schema.properties?.next_follow_up as { 'x-timezone'?: string } | undefined;
	return knownTz(f?.['x-timezone'] ?? DEFAULT_TZ);
}

import type { EntityInfo, EntityRow } from '$lib/types';

/**
 * A row's title as a person reads it: the title field, or its Persian label
 * when that field is a choice (a working hours row is titled by its day).
 */
export function rowTitle(info: EntityInfo | null, data: EntityRow['data']): string | null {
	if (!info) return null;
	const v = data[info.title_field];
	const field = info.schema.properties?.[info.title_field];
	const at = field?.enum?.findIndex((e) => e === v) ?? -1;
	const label = at >= 0 ? field?.['x-labels']?.[at] : undefined;
	if (label) return label;
	return typeof v === 'string' && v !== '' ? v : null;
}

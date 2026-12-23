/**
 * The site's own word for whom a booking is with (booking settings
 * `provider_label`: «آرایشگر», «وکیل»…), put on the panel's titles of the
 * booking records. Nothing set, or the default «پزشک», keeps them as served.
 */
import type { EntityInfo, ModuleInfo } from '$lib/types';

const DEFAULT = 'پزشک';

export function wordFor(e: EntityInfo, word: string): EntityInfo {
	const many = `${word}\u200cها`;
	const own =
		e.type === 'provider'
			? { label: word, label_plural: many }
			: e.type === 'provider_service'
				? { label: `خدمتِ ${word}`, label_plural: `خدمات ${many}` }
				: {};
	const properties = e.schema?.properties;
	if (!properties) return { ...e, ...own };
	return {
		...e,
		...own,
		schema: {
			...e.schema,
			properties: Object.fromEntries(
				Object.entries(properties).map(([name, f]) => [name, f['x-ref'] === 'provider' ? { ...f, 'x-label': word } : f])
			)
		}
	};
}

export function withProviderWord(mods: ModuleInfo[], label: string | undefined): ModuleInfo[] {
	const word = label?.trim();
	if (!word || word === DEFAULT) return mods;
	return mods.map((m) => (m.id === 'appointments' ? { ...m, entities: m.entities.map((e) => wordFor(e, word)) } : m));
}

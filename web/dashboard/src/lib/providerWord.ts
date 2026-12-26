/**
 * The site's own word for whom a booking is with (booking settings
 * `provider_label`: «آرایشگر», «وکیل»…), put on the panel's titles of the
 * booking records. Nothing set, or the default «پزشک», keeps them as served.
 */
import { LATIN, LOCALE } from '$lib/i18n';
import type { EntityInfo, ModuleInfo } from '$lib/types';

/** The word the server sends when the owner set none. */
export const DEFAULT_PROVIDER = 'پزشک';

export function wordFor(e: EntityInfo, word: string): EntityInfo {
	// The owner's word stays as typed; in English nothing Persian is put around it.
	const en = LATIN;
	const many = en ? word : `${word}\u200cها`;
	const own =
		e.type === 'provider'
			? { label: word, label_plural: many }
			: e.type === 'provider_service'
				? LOCALE === 'pt'
					? { label: `${word}: serviço`, label_plural: `${word}: serviços` }
					: { label: en ? `${word}: service` : `خدمتِ ${word}`, label_plural: en ? `${word}: services` : `خدمات ${many}` }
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
	if (!word || word === DEFAULT_PROVIDER) return mods;
	return mods.map((m) => (m.id === 'appointments' ? { ...m, entities: m.entities.map((e) => wordFor(e, word)) } : m));
}

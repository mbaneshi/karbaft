import { request } from './core';
import { runCommand } from './commands';

export type TranslationState = 'missing' | 'done' | 'stale' | 'orphan';

/** One translatable field: the site's base text beside its translation. */
export interface TranslationRow {
	path: string;
	/** The base-language text; `null` for an orphan (its base text is gone). */
	base: string | null;
	text: string | null;
	state: TranslationState;
}
export interface TranslationView {
	published: boolean;
	fields: TranslationRow[];
}

/** `GET /v1/translations/{lang}/{type}/{id}`; `type` is `page` or `settings` (`site` / `chrome`). */
export const translationView = (lang: string, type: string, id: string) =>
	request<TranslationView>('GET', `/v1/translations/${encodeURIComponent(lang)}/${encodeURIComponent(type)}/${encodeURIComponent(id)}`);

/** `translation.set`: a patch (an empty text removes that field); `published` left out keeps the stored value. */
export const setTranslation = (input: {
	target_type: string;
	target_id: string;
	lang: string;
	fields: Record<string, string>;
	published?: boolean;
}) => runCommand('translation.set', input);

/** The two texts of the whole site that are translated, beside its pages and posts: its settings groups. */
export const SITE_TEXTS = { siteName: { type: 'settings', id: 'site' }, chrome: { type: 'settings', id: 'chrome' } } as const;

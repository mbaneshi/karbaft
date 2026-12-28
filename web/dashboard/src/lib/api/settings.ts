import { LOCALE, type Locale } from '$lib/i18n';
import { keepUntilWrite, request } from './core';
import type { Group, Revision } from '$lib/types';

/** The program's name for the home page, in the languages that are not Persian. */
const HOME_TITLE: Partial<Record<Locale, string>> = { en: 'Home page', pt: 'Página inicial' };

export const schema = () => keepUntilWrite('schema', () => request<{ groups: Group[] }>('GET', '/v1/schema'));
export const getSettings = (group: string) =>
	request<{ value: Record<string, unknown>; version: number }>(
		'GET',
		`/v1/settings/${encodeURIComponent(group)}`
	);
export const themeRevisions = () =>
	request<{ items: Revision[] }>('GET', '/v1/settings/theme/revisions').then((r) => r.items);
export const putSettings = (group: string, value: Record<string, unknown>, version: number) =>
	request<{ version: number }>('PUT', `/v1/settings/${encodeURIComponent(group)}`, {
		value,
		version
	});

/** Tokens per colour mode and the mode-independent ones, as `POST /v1/theme/derive` returns them. */
export interface DerivedTheme {
	ok: true;
	derivation_version: number;
	modes: { light: Record<string, string>; dark: Record<string, string> };
	statics: Record<string, string>;
	verdict: { pass: boolean; adjusted: number };
}

/** A colour that cannot serve its role: which field, against what, and the nearest passing colour. */
export interface ThemeRefusal {
	ok: false;
	refusal: { field: string; scope: string; text: string; surface: string; ratio: number; min: number; suggestion: string; message: string };
}

/** The live verdict for an unsaved theme; writes nothing (needs `settings:write`). */
export const deriveTheme = (value: Record<string, unknown>, signal?: AbortSignal) =>
	request<DerivedTheme | ThemeRefusal>('POST', '/v1/theme/derive', value, signal);

/** `POST /v1/theme/preview`: one of the site's own pages drawn with draft values (FD-27). */
export interface SitePreview {
	/** The page as the public renderer draws it. */
	html: string;
	/** Pages that can be previewed, the home page first. */
	pages: { slug: string; title: string }[];
	/** The brand colours in effect for the drafted theme. */
	colors: { primary: string; accent: string } | null;
}

/** Draws `page` (default the home page) with a draft `theme` and/or `site`; writes nothing. */
export const previewSite = (
	draft: {
		theme?: Record<string, unknown>;
		site?: Record<string, unknown>;
		page?: string;
		/** A page as it is being edited, drawn instead of the stored one (Composer). */
		draft_page?: { slug: string; title: string; doc: unknown };
	},
	signal?: AbortSignal
) =>
	request<SitePreview>('POST', '/v1/theme/preview', draft, signal).then((p) =>
		// The home page's name is the program's; every other title is the owner's.
		LOCALE !== 'fa' ? { ...p, pages: p.pages.map((x) => (x.slug === 'home' ? { ...x, title: HOME_TITLE[LOCALE] ?? 'Home page' } : x)) } : p
	);

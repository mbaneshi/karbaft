/**
 * Dashboard language (ADR 0028, slice 5). The dashboard is a client-only app, so the
 * language is read once at start-up and a switch reloads the page. A message file keeps
 * its Persian export and adds an English twin of the exact same shape:
 * `export const SHELL = bilingual({ ... }, { ... })`. Components do not change.
 */
export type Locale = 'fa' | 'en';

const KEY = 'karb.dashboard.lang';

/**
 * A person's own choice wins; with none, the language the server marked on the
 * page (English on a Portuguese site), else Persian, the platform default.
 */
export function readLocale(raw: string | null | undefined, served?: string | null): Locale {
	if (raw === 'en' || raw === 'fa') return raw;
	return served === 'en' ? 'en' : 'fa';
}

function stored(): string | null {
	try {
		return typeof localStorage === 'undefined' ? null : localStorage.getItem(KEY);
	} catch {
		return null;
	}
}

/** The language of this page load. */
export const LOCALE: Locale = readLocale(
	stored(),
	typeof document === 'undefined' ? null : document.documentElement.dataset.defaultLang
);

/** `ltr` for English, `rtl` for Persian. */
export const DIR: 'ltr' | 'rtl' = LOCALE === 'en' ? 'ltr' : 'rtl';

/** Between two things in a row: a day and an hour, the names in a list. */
export const COMMA = LOCALE === 'en' ? ', ' : '، ';

/** "3 Dec to 9 Dec", in the reader's language. */
export const spanText = (from: string, to: string): string => (LOCALE === 'en' ? `${from} to ${to}` : `از ${from} تا ${to}`);

/** Remember a language and reload so every message file resolves again. */
export function setLocale(next: Locale): void {
	try {
		localStorage.setItem(KEY, next);
	} catch {
		/* private mode: the switch lasts until the tab closes */
	}
	location.reload();
}

/** Put the language and direction on `<html>` (the shell ships Persian). */
export function applyLocale(): void {
	document.documentElement.lang = LOCALE;
	document.documentElement.dir = DIR;
}

type Plain = Record<string, unknown>;

function merge(fa: unknown, en: unknown): unknown {
	if (en === undefined) return fa;
	if (Array.isArray(fa) && Array.isArray(en)) return en;
	if (fa && en && typeof fa === 'object' && typeof en === 'object') {
		const out: Plain = { ...(fa as Plain) };
		for (const k of Object.keys(en as Plain)) out[k] = merge((fa as Plain)[k], (en as Plain)[k]);
		return out;
	}
	return en;
}

/** The right twin for a locale; a key missing from English keeps its Persian text. */
export function resolve<T>(locale: Locale, fa: T, en: T): T {
	return locale === 'en' ? (merge(fa, en) as T) : fa;
}

/** Widen string literals so an `as const` Persian object accepts an English twin. */
export type Twin<T> = T extends string
	? string
	: T extends (...a: infer A) => infer R
		? (...a: A) => Twin<R>
		: T extends readonly (infer U)[]
			? Twin<U>[]
			: T extends object
				? { [K in keyof T]: Twin<T[K]> }
				: T;

/** A message file's export: Persian source plus an English twin of the same shape. */
export function bilingual<T>(fa: T, en: Twin<T>): T {
	return resolve(LOCALE, fa, en as unknown as T);
}

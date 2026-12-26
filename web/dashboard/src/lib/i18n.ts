/**
 * Dashboard language (ADR 0028, slice 5). The dashboard is a client-only app, so the
 * language is read once at start-up and a switch reloads the page. A message file keeps
 * its Persian export and adds an English twin of the exact same shape:
 * `export const SHELL = bilingual({ ... }, { ... })`. Components do not change.
 * A third, optional twin is Portuguese: `bilingual({ ... }, { ... }, { ... })`. A key the
 * Portuguese twin lacks shows its English text, never Persian.
 */
export type Locale = 'fa' | 'en' | 'pt';

const KEY = 'karb.dashboard.lang';

/**
 * A person's own choice wins; with none, the language the server marked on the
 * page (English or Portuguese), else Persian, the platform default.
 */
export function readLocale(raw: string | null | undefined, served?: string | null): Locale {
	if (raw === 'en' || raw === 'fa' || raw === 'pt') return raw;
	return served === 'en' || served === 'pt' ? served : 'fa';
}

function stored(): string | null {
	try {
		return typeof localStorage === 'undefined' ? null : localStorage.getItem(KEY);
	} catch {
		return null;
	}
}

/** The language the server marked on the page, or null: tells which kind of site this is. */
export const SERVED: string | null =
	typeof document === 'undefined' ? null : (document.documentElement.dataset.defaultLang ?? null);

/** The language of this page load. */
export const LOCALE: Locale = readLocale(
	stored(),
	typeof document === 'undefined' ? null : document.documentElement.dataset.defaultLang
);

/** True for the two left-to-right Latin-script languages: Gregorian dates, Latin digits, `ltr`. */
export const LATIN: boolean = LOCALE !== 'fa';

/** `ltr` for English and Portuguese, `rtl` for Persian. */
export const DIR: 'ltr' | 'rtl' = LATIN ? 'ltr' : 'rtl';

/** The locale tag for numbers, and for dates (Persian dates keep the Persian calendar). Never derived from direction. */
export const NUMBER_TAG: string = { fa: 'fa-IR', en: 'en-US', pt: 'pt-PT' }[LOCALE];
export const DATE_TAG: string = { fa: 'fa-IR-u-ca-persian', en: 'en-GB', pt: 'pt-PT' }[LOCALE];

/** The `lang` attribute for each language of the dashboard. */
const HTML_LANG: Record<Locale, string> = { fa: 'fa', en: 'en', pt: 'pt-PT' };

/** Between two things in a row: a day and an hour, the names in a list. */
export const COMMA = LATIN ? ', ' : '، ';

/** "3 Dec to 9 Dec", in the reader's language. */
export const spanText = (from: string, to: string): string =>
	LOCALE === 'en' ? `${from} to ${to}` : LOCALE === 'pt' ? `${from} a ${to}` : `از ${from} تا ${to}`;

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
	document.documentElement.lang = HTML_LANG[LOCALE];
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

/**
 * The right twin for a locale. A key missing from English keeps its Persian text; a key missing
 * from Portuguese shows its English text (and Persian only when English lacks it too).
 */
export function resolve<T>(locale: Locale, fa: T, en: T, pt?: T): T {
	if (locale === 'fa') return fa;
	const english = merge(fa, en);
	return locale === 'pt' ? (merge(english, pt) as T) : (english as T);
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

/** A message file's export: Persian source, an English twin and an optional Portuguese twin, all of the same shape. */
export function bilingual<T>(fa: T, en: Twin<T>, pt?: Twin<T>): T {
	// `env` is missing when Playwright loads a message file in plain Node.
	if (import.meta.env?.MODE === 'test') REGISTRY.push({ file: callerFile(), en, pt });
	return resolve(LOCALE, fa, en as unknown as T, pt as unknown as T | undefined);
}

/** Every `bilingual()` call, with the file it came from, filled only under test, so a test can count what Portuguese still lacks. */
export const REGISTRY: { file: string; en: unknown; pt?: unknown }[] = [];

function callerFile(): string {
	const line = new Error().stack?.split('\n')[3] ?? '';
	const m = /(?:\/src\/|\()([^():]*?\.(?:ts|svelte))/.exec(line);
	return m ? m[1].replace(/^.*\/src\//, '') : '?';
}

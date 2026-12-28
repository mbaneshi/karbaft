import { LOCALE } from './i18n';

/**
 * English for the names the program serves in Persian: record types, fields,
 * choices, settings groups, views and help lines. It is applied to the
 * definition reads only, never to a record or a saved setting, so words a
 * person typed stay as typed. `crates/server/tests/english_names.rs` asks a
 * running program for these reads and names every entry that is missing.
 * A key with `{}` is a sentence the server composes; `{=}` keeps what it
 * holds (a name somebody typed).
 */

/** The reads that hold definitions, not data. The Rust test calls the same list. */
export const DEFINITIONS = [
	'/v1/schema',
	'/v1/modules',
	'/v1/views',
	'/v1/compositions/shipped',
	'/v1/daftar/tables',
	'/v1/mcp/types',
	'/v1/api/names'
];

/** Keys whose text a screen shows. Stored values (`enum`, `default`, `const`) are never here. */
const SHOWN = new Set(['label', 'label_plural', 'title', 'description', 'hint', 'text', 'x-label', 'x-labels', 'x-hint', 'x-description']);
/**
 * Sample content: every text in it is ours. It is copied into pages, so
 * visitors read it: its language is the site's, not the dashboard's.
 */
const SAMPLES = 'fixtures';

type Names = Record<string, string>;
interface Pattern {
	match: RegExp;
	english: string;
	keep: boolean[];
}

function patterns(names: Names): Pattern[] {
	const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	return Object.entries(names)
		.filter(([fa]) => /\{=?\}/.test(fa))
		.map(([fa, english]) => {
			const parts = fa.split(/(\{=?\})/);
			return {
				match: new RegExp(`^${parts.map((p, i) => (i % 2 ? '(.+?)' : escape(p))).join('')}$`, 's'),
				english,
				keep: parts.filter((_, i) => i % 2).map((p) => p === '{=}')
			};
		});
}

const latin = (s: string) => s.replace(/[۰-۹]/g, (d) => String(d.charCodeAt(0) - 0x06f0));

/**
 * A copy of `data` with every name the dictionary has in English. With
 * `samples` off the sample content stays as served (Persian).
 */
export function inEnglish<T>(data: T, names: Names, samples = true): T {
	const composed = patterns(names);
	const one = (fa: string): string => {
		const exact = Object.hasOwn(names, fa) ? names[fa] : undefined;
		if (exact !== undefined) return exact;
		for (const p of composed) {
			const found = p.match.exec(fa);
			if (!found) continue;
			let i = 0;
			return p.english.replace(/\{=?\}/g, () => {
				const held = found[i + 1]!;
				return p.keep[i++] ? held : latin(one(held));
			});
		}
		return fa;
	};
	const walk = (v: unknown, shown: boolean, sample: boolean): unknown => {
		if (typeof v === 'string') return (sample ? samples : shown) ? one(v) : v;
		if (Array.isArray(v)) return v.map((x) => walk(x, shown, sample));
		if (v === null || typeof v !== 'object') return v;
		return Object.fromEntries(
			Object.entries(v).map(([k, x]) => {
				// A shown key holds a text, a list of texts, or (`x-labels`) a map of them.
				// A field that happens to be named `title` holds a schema: go on as usual.
				if (k === 'x-labels' && x !== null && typeof x === 'object' && !Array.isArray(x)) {
					return [k, Object.fromEntries(Object.entries(x).map(([choice, label]) => [choice, walk(label, true, sample)]))];
				}
				const texts = SHOWN.has(k) && (typeof x === 'string' || Array.isArray(x));
				return [k, walk(x, texts, sample || k === SAMPLES)];
			})
		);
	};
	return walk(data, false, false) as T;
}

/** A module's translations of the labels its crate sends: only the language in use is read. */
const MODULE_NAMES_EN = import.meta.glob<Record<string, string>>('../routes/*/names/en.json', { import: 'default' });
const MODULE_NAMES_PT = import.meta.glob<Record<string, string>>('../routes/*/names/pt.json', { import: 'default' });
const moduleNames = async (found: Record<string, () => Promise<Record<string, string>>>) =>
	Object.assign({}, ...(await Promise.all(Object.values(found).map((load) => load()))));

let base: Promise<string | undefined> | undefined;

/** The site's language, asked once a page load; a failed question is asked again. */
function siteLanguage(ask: () => Promise<{ language?: string }>): Promise<string | undefined> {
	base ??= ask().then(
		(info) => info.language,
		() => ((base = undefined), undefined)
	);
	return base;
}

/**
 * `data` read from `path`, in English (or Portuguese, with English where a name is missing). The dictionary is fetched only when this
 * runs. A Persian site keeps its Persian samples, and so does a site whose
 * language is not known.
 */
export async function named<T>(path: string, data: T, info: () => Promise<{ language?: string }>): Promise<T> {
	if (!DEFINITIONS.includes(path)) return data;
	const [names, language] = await Promise.all([import('$lib/messages/en/server-names.json'), siteLanguage(info)]);
	// A module's own names (routes/<module>/names/<language>.json) lie over the shared ones.
	const english = { ...names.default, ...(await moduleNames(MODULE_NAMES_EN)) };
	// Portuguese lays its own names over the English ones: a name it lacks shows in English, never Persian.
	const dictionary =
		LOCALE === 'pt'
			? { ...english, ...(await import('$lib/messages/pt/server-names.json')).default, ...(await moduleNames(MODULE_NAMES_PT)) }
			: english;
	return inEnglish(data, dictionary, language !== undefined && language !== 'fa');
}

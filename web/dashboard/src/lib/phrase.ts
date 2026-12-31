import { NUMBER_TAG } from './i18n';

/**
 * A sentence of the message files is a text, never a function: `{name}` marks
 * the place of a word, a date or a number. So a text can be listed, translated
 * or replaced without touching code, and a file of texts is plain data.
 */
export type Places = Record<string, string | number>;

/**
 * A sentence that changes with a count `n`. `none` is for exactly 0; the
 * others are the language's own plural forms (Intl.PluralRules). A language
 * writes the ones it has; `other` stands for the rest.
 */
export type Counted = { none?: string; zero?: string; one?: string; two?: string; few?: string; many?: string; other: string };

const plural = new Intl.PluralRules(NUMBER_TAG);

/**
 * The sentence with its places filled. A number is written in the reader's
 * digits; a text goes in as it is. A place with no value stays as `{name}`, to
 * be seen, not hidden.
 */
export function phrase(text: string, places: Places): string;
export function phrase(text: Counted, places: Places & { n: number }): string;
export function phrase(text: string | Counted, places: Places): string {
	const n = Number(places.n);
	const sentence = typeof text === 'string' ? text : ((n === 0 ? text.none : undefined) ?? text[plural.select(n)] ?? text.other);
	return sentence.replace(/\{(\w+)\}/g, (place, name: string) => {
		const value = Object.hasOwn(places, name) ? places[name] : undefined;
		return value === undefined ? place : typeof value === 'number' ? value.toLocaleString(NUMBER_TAG) : value;
	});
}

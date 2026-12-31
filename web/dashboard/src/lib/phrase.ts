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

/** The places a text names, read out of its type. */
type NamesIn<T extends string> = T extends `${string}{${infer Name}}${infer Rest}` ? Name | NamesIn<Rest> : never;
/** Every place of the text and no other; a text known only as a string takes any. */
type Filled<T extends string> = string extends T ? Places : Record<NamesIn<T>, string | number>;

const plural = new Intl.PluralRules(NUMBER_TAG);

/**
 * The sentence with its places filled: plain text, never HTML.
 *
 * - A number is an amount, written with thousands in the reader's digits. A year, a phone or a code is no
 *   amount: give it as text, and it goes in as it is.
 * - Only `n` chooses the form of a sentence that counts, whatever other numbers stand in it.
 * - The text is chosen first and filled once: a value is never filled again, whatever it says.
 * - A place with no value stays as `{name}`, to be seen, not hidden.
 *
 * A text's address (`colleagues.offTitle`) is a contract once used: documents, translations and a site's own
 * words name it. `sentences.json` holds the addresses; `phrase.test.ts` is red when one goes.
 */
export function phrase<const T extends string>(text: T, places: Filled<T>): string;
export function phrase<const T extends Counted>(text: T, places: Filled<T['other']> & { n: number }): string;
export function phrase(text: string | Counted, places: Places): string {
	const n = Number(places.n);
	const sentence = typeof text === 'string' ? text : ((n === 0 ? text.none : undefined) ?? text[plural.select(n)] ?? text.other);
	return sentence.replace(/\{(\w+)\}/g, (place, name: string) => {
		const value = Object.hasOwn(places, name) ? places[name] : undefined;
		return value === undefined ? place : typeof value === 'number' ? value.toLocaleString(NUMBER_TAG) : value;
	});
}

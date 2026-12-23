/**
 * Proposed text can be model or visitor text, so it is shown as it is:
 * characters that change the direction of text become visible marks, and
 * every number is kept left to right.
 */

const MARKS: Record<string, string> = {
	'\u061c': 'ALM',
	'\u200e': 'LRM',
	'\u200f': 'RLM',
	'\u202a': 'LRE',
	'\u202b': 'RLE',
	'\u202c': 'PDF',
	'\u202d': 'LRO',
	'\u202e': 'RLO',
	'\u2066': 'LRI',
	'\u2067': 'RLI',
	'\u2068': 'FSI',
	'\u2069': 'PDI'
};

export type Segment = { kind: 'plain' | 'number' | 'mark'; text: string };

/** A direction control, or a number with its sign, separators and spaced groups. */
const SPECIAL = /([\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069])|([+\-−]?[0-9۰-۹٠-٩]+(?:[ .,:/\-٫٬][0-9۰-۹٠-٩]+)*[%٪]?)/g;

export function segments(value: string): Segment[] {
	const out: Segment[] = [];
	let at = 0;
	for (const m of value.matchAll(SPECIAL)) {
		if (m.index > at) out.push({ kind: 'plain', text: value.slice(at, m.index) });
		out.push(m[1] ? { kind: 'mark', text: MARKS[m[1]] } : { kind: 'number', text: m[0] });
		at = m.index + m[0].length;
	}
	if (at < value.length) out.push({ kind: 'plain', text: value.slice(at) });
	return out;
}

/** A field with nothing in it. */
export const isEmpty = (v: unknown): boolean =>
	v === undefined ||
	v === null ||
	v === '' ||
	(Array.isArray(v) && v.length === 0) ||
	(typeof v === 'object' && Object.keys(v).length === 0);

/** One picture of a value: the stored file's address on this site, and its text. */
export type Photo = { src: string | null; alt: string };

const MEDIA_ID = /^[0-9A-Za-z-]{1,64}$/;
const MEDIA_PATH = /^\/media\/[0-9A-Za-z-]{1,64}(\?w=\d+)?$/;

/** Only this site's stored media is loaded; any other address is counted, not fetched. */
const srcOf = (v: string): string | null => (MEDIA_PATH.test(v) ? v : MEDIA_ID.test(v) ? `/media/${v}?w=160` : null);

/** The pictures a value holds: a stored media address, or a list of `{image, alt}`; `null` for anything else. */
export function photosOf(v: unknown): Photo[] | null {
	if (typeof v === 'string') return MEDIA_PATH.test(v) ? [{ src: v, alt: '' }] : null;
	if (!Array.isArray(v) || v.length === 0) return null;
	if (!v.every((x) => typeof x === 'object' && x !== null && typeof x.image === 'string')) return null;
	return v.map((x: { image: string; alt?: unknown }) => ({ src: srcOf(x.image), alt: typeof x.alt === 'string' ? x.alt : '' }));
}

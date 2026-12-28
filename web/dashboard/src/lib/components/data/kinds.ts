/**
 * Column kinds that show a value by what it means: a picture, money, a row of
 * another record type (by its title), a yes or no with two named values. Read
 * from the record's schema (`x-widget`, `x-money`, `x-ref`, `x-labels`);
 * nothing here names a module or a field. The names are drafts (docs/operations/ui-engine/product-list.md).
 */
import { mediaUrl } from '$lib/api/storage';
import { KIT_DATA } from '$lib/messages/kit-data';
import { showAmount } from '$lib/money';
import type { FieldSchema, ObjectSchema } from '$lib/types';
import type { TableColumn } from './table';

export type Tone = 'neutral' | 'info' | 'success' | 'warning' | 'danger';

interface Named {
	text: string;
	tone: Tone;
}

export type Show =
	/** A media address, a stored file's id, or a list of objects holding one (`image`, `alt`). */
	| { as: 'image'; image?: string; alt?: string }
	| { as: 'money'; currency: string; zero?: string }
	/** `titles` is `{id: title}` of the referenced rows that could be read; absent while they are on the way. */
	| { as: 'reference'; type: string; titles?: Record<string, string> }
	/** The two words of a yes or no: the wording keys of the field's `x-labels`, in the reader's language. */
	| { as: 'yesno'; yes: Named; no: Named; named: boolean };

type Node = FieldSchema & { $ref?: string; anyOf?: Node[]; items?: Node; properties?: Record<string, Node>; 'x-ref'?: string };

/** A schema node through `$ref` and the `anyOf` of an optional field. */
function resolve(node: Node | undefined, root: ObjectSchema): Node | undefined {
	if (!node) return undefined;
	const defs = (root as { $defs?: Record<string, Node> }).$defs ?? {};
	if (node.$ref) return resolve(defs[node.$ref.split('/').pop()!], root);
	const some = node.anyOf?.find((n) => (n as { type?: unknown }).type !== 'null');
	return some ? { ...resolve(some, root), ...node, anyOf: undefined } : node;
}

const PICTURES = ['image', 'image_file'];

function imageOf(node: Node, root: ObjectSchema): Show | undefined {
	if (PICTURES.includes(node['x-widget'] ?? '')) return { as: 'image' };
	const item = resolve(node.items, root);
	const image = Object.entries(item?.properties ?? {}).find(([, p]) => PICTURES.includes(p['x-widget'] ?? ''))?.[0];
	return image ? { as: 'image', image, alt: item?.properties?.alt ? 'alt' : undefined } : undefined;
}

/** How one field is shown; undefined: as its plain kind. All of it is in the record's schema. */
export function showOf(
	node: FieldSchema | undefined,
	root: ObjectSchema,
	currency: string,
	words: Record<string, string> = {}
): Show | undefined {
	const n = resolve(node as Node | undefined, root);
	if (!n) return undefined;
	if (n['x-ref']) return { as: 'reference', type: n['x-ref'] };
	if (n['x-money']) return { as: 'money', currency };
	const type = ([] as unknown[]).concat((n as { type?: unknown }).type);
	if (type.includes('boolean')) {
		const keys = (n['x-labels'] ?? {}) as { true?: string; false?: string };
		const yes = words[keys.true ?? ''];
		const no = words[keys.false ?? ''];
		// The record says what a value means; the colour is the kit's.
		const tones = ((n as { 'x-tones'?: Record<string, string> })['x-tones'] ?? {}) as Record<string, string>;
		const tone = (v: string): Tone => (tones[v] === 'good' ? 'success' : tones[v] === 'attention' ? 'warning' : 'neutral');
		return {
			as: 'yesno',
			named: !!(yes && no),
			yes: { text: yes ?? KIT_DATA.yes, tone: tone('true') },
			no: { text: no ?? KIT_DATA.no, tone: tone('false') }
		};
	}
	return imageOf(n, root);
}

/** The picture a value holds; null when it holds none. */
export function pictureOf(value: unknown, show: Show & { as: 'image' }, width: number): { src: string; alt: string } | null {
	const one = Array.isArray(value) ? value.find((v) => v && typeof v === 'object' && show.image && (v as Record<string, unknown>)[show.image]) : value;
	const obj = one && typeof one === 'object' ? (one as Record<string, unknown>) : null;
	const id = obj ? obj[show.image!] : one;
	if (typeof id !== 'string' || id === '') return null;
	const alt = obj && show.alt ? obj[show.alt] : '';
	// Only the site's own media: an address is taken when it is a path here, never another origin.
	if (id.startsWith('/')) return id.startsWith('//') ? null : { src: id.startsWith('/media/') ? `${id}?w=${width}` : id, alt: String(alt ?? '') };
	return id.includes(':') ? null : { src: mediaUrl(id, width), alt: String(alt ?? '') };
}

/** The words of a value that is money, a reference or a yes or no; empty when there is none. */
export function wordsOf(value: unknown, show: Show): string {
	if (value === null || value === undefined || value === '') return '';
	if (show.as === 'money') {
		if (typeof value !== 'number') return String(value);
		if (value === 0 && show.zero) return show.zero;
		return showAmount(value, show.currency, 'rial');
	}
	// A title that could not be read leaves the id: an empty cell would claim there is nothing.
	if (show.as === 'reference') return show.titles ? (show.titles[String(value)] ?? String(value)) : '';
	if (show.as === 'yesno') return value === true || value === 1 || value === 'true' ? show.yes.text : show.no.text;
	return '';
}

/** The ready choices of a column's filter; undefined when it is typed. */
export function choicesOf(col: TableColumn | undefined): { value: string; label: string }[] | undefined {
	const show = col?.show;
	if (show?.as === 'reference') return Object.entries(show.titles ?? {}).map(([value, label]) => ({ value, label }));
	if (show?.as === 'yesno') return [
		{ value: 'true', label: show.yes.text },
		{ value: 'false', label: show.no.text }
	];
	return undefined;
}

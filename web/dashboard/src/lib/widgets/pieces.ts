// A site's pieces as editor data (UI primitives stage 5c-2, ADR 0039): the
// library's rows as picker entries, an instance to place, a piece made from
// a selection ("save as piece", decision P17), and a page from a template
// (decision P16: the template's body is a page tree, copied into a new page).

import type { DocSection, Doc, PageBlock, PageNode } from '$lib/pageOps';
import type { BlockDef, FieldSchema, SlotDecl } from '$lib/types';

/** A stored piece version (`GET /v1/entities/composition`). */
export interface PieceRow {
	id: string;
	version: number;
	data: Record<string, unknown>;
}

/** A piece as the kernel stores it (`PieceDef`). */
export interface Piece {
	type: string;
	version: number;
	label: string;
	hint: string;
	description: string;
	region: 'page' | 'page_template';
	schema: { type: 'object'; properties: Record<string, FieldSchema>; 'x-order'?: string[]; additionalProperties?: boolean };
	variants: { id: string; label: string; hint?: string; body: PageNode }[];
	slots: SlotDecl[];
	fixtures: Record<string, unknown>[];
}

/** A twin the server ships (`GET /v1/compositions/shipped`, stage 5d): version 2 of a block. */
export interface Shipped {
	type: string;
	version: number;
	label: string;
	variants: string[];
}

/**
 * Each twin as a picker entry at its version, with its block's schema,
 * variants and group: a twin has the block's own props (decision V5).
 * Placed like the block, with no sample props and no slots.
 */
export function twinDefs(shipped: Shipped[], defs: BlockDef[]): BlockDef[] {
	return shipped.flatMap((s) => {
		const d = defs.find((x) => x.type === s.type);
		return d ? [{ ...d, version: s.version, slots: [], fixtures: undefined }] : [];
	});
}

/** The picker group pieces are listed under. */
export const PIECE_GROUP = 'pieces';
/** The kernel's prefix of a site's piece types. */
export const LIB_PREFIX = 'lib_';
export const SLOT = 'slot';

const asPiece = (r: PieceRow) => r.data as unknown as Piece;
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v));

/** One piece version as a picker entry. */
function asDef(p: Piece): BlockDef {
	return {
		type: p.type,
		label: p.label,
		hint: p.hint || undefined,
		description: p.description || undefined,
		icon: 'squares',
		group: PIECE_GROUP,
		schema: p.schema as BlockDef['schema'],
		variants: p.variants.map((v) => ({ id: v.id, label: v.label, hint: v.hint, description: '' })),
		version: p.version,
		slots: p.slots ?? [],
		region: p.region,
		fixtures: p.fixtures?.slice(0, 1)
	};
}

/** The latest version of each type placeable in a section, by type. */
export function pieceDefs(rows: PieceRow[]): BlockDef[] {
	const latest = new Map<string, Piece>();
	for (const p of rows.map(asPiece)) {
		if (p.region !== 'page') continue;
		const had = latest.get(p.type);
		if (!had || had.version < p.version) latest.set(p.type, p);
	}
	return [...latest.values()].sort((a, b) => a.type.localeCompare(b.type)).map(asDef);
}

/** Every stored version as a picker entry. */
export const allPieceDefs = (rows: PieceRow[]): BlockDef[] => rows.map(asPiece).map(asDef);

/** One version as a picker entry (the version an instance is pinned to). */
export function pieceVersion(rows: PieceRow[], type: string, version: number): BlockDef | undefined {
	const p = rows.map(asPiece).find((p) => p.type === type && p.version === version);
	return p && asDef(p);
}

/** The page templates, the latest version of each. */
export function templates(rows: PieceRow[]): Piece[] {
	const latest = new Map<string, Piece>();
	for (const p of rows.map(asPiece)) {
		if (p.region !== 'page_template') continue;
		const had = latest.get(p.type);
		if (!had || had.version < p.version) latest.set(p.type, p);
	}
	return [...latest.values()];
}

/** A new instance of `def` (a piece at its latest version) with its first fixture and an empty fill per slot. */
export function instanceOf(def: BlockDef, newId: () => string): PageBlock {
	const id = newId();
	const props = copy(def.fixtures?.[0] ?? {});
	const children = (def.slots ?? []).map((s) => ({ id: `${id}-${s.name}`.slice(0, 40), type: SLOT, props: { name: s.name }, children: [] }));
	return { id, type: def.type, version: def.version, props, ...(children.length ? { children } : {}) };
}

/** A field of a selection that "save as piece" may make a prop. */
export interface PieceField {
	/** The node holding it. */
	id: string;
	key: string;
	/** «تیتر: متن تیتر», for the dialog. */
	label: string;
	value: unknown;
	schema: FieldSchema;
}

const IMAGE = /_src$/;
const isText = (s: FieldSchema | undefined) => s?.type === 'string' || (Array.isArray(s?.type) && s.type.includes('string'));

/** The text, link, image and list fields of every node of `selection`, in document order; an image's alt goes with its source. */
export function fieldsOf(selection: PageBlock, defs: BlockDef[]): PieceField[] {
	const out: PieceField[] = [];
	const visit = (b: PageBlock) => {
		const def = defs.find((d) => d.type === b.type);
		const props = (def?.schema.properties ?? {}) as Record<string, FieldSchema>;
		for (const [key, schema] of Object.entries(props)) {
			const value = b.props?.[key];
			if (value === undefined || value === '' || key.endsWith('_alt')) continue;
			const list = schema.type === 'array' && (schema.items as FieldSchema | undefined)?.type === 'object';
			if (!isText(schema) && !list) continue;
			out.push({ id: b.id, key, label: `${def?.label ?? b.type}: ${String(schema['x-label'] ?? key)}`, value, schema });
		}
		for (const c of b.children ?? []) visit(c);
	};
	visit(selection);
	return out;
}

/** A field made a prop: its node, its key and the prop's name. */
export interface Ticked {
	id: string;
	key: string;
	name: string;
}

/**
 * A piece of region `page` from `selection` (one block or container): the
 * selection's own ids as body ids; each ticked field becomes a prop (the body
 * gets the path, the fixture the current value), an image source taking its
 * alt text along as `<name without _src>_alt`; every other value stays literal.
 */
export function toPiece(selection: PageBlock, ticked: Ticked[], defs: BlockDef[], meta: { type: string; label: string; hint: string }): Piece {
	const body = copy(selection) as PageNode;
	const properties: Record<string, FieldSchema> = {};
	const fixture: Record<string, unknown> = {};
	const find = (n: PageNode, id: string): PageNode | undefined => (n.id === id ? n : (n.children ?? []).map((c) => find(c, id)).find(Boolean));
	for (const t of ticked) {
		const node = find(body, t.id);
		const def = defs.find((d) => d.type === node?.type);
		const schema = (def?.schema.properties as Record<string, FieldSchema> | undefined)?.[t.key];
		if (!node || !schema) continue;
		const pairs: [string, string][] = [[t.key, t.name]];
		if (IMAGE.test(t.key)) pairs.push([t.key.replace(IMAGE, '_alt'), t.name.replace(IMAGE, '_alt')]);
		for (const [key, name] of pairs) {
			const s = (def!.schema.properties as Record<string, FieldSchema>)[key];
			if (!s || (node.props[key] === undefined && key === t.key)) continue;
			properties[name] = propSchema(s, key);
			fixture[name] = node.props[key] ?? '';
			node.props[key] = `{{props.${name}}}`;
		}
	}
	return {
		type: meta.type,
		version: 1,
		label: meta.label,
		hint: meta.hint,
		description: '',
		region: 'page',
		schema: { type: 'object', additionalProperties: false, 'x-order': Object.keys(properties), properties },
		variants: [{ id: 'default', label: meta.label, body: strip(body) }],
		slots: [],
		fixtures: [fixture]
	};
}

/**
 * A block's field schema as a piece's prop (the kernel's decision P7): one
 * string type; an image source on the site or https; any other text bounded
 * (2,000) unless it is markdown or a choice; a list at most 48 items.
 */
function propSchema(s: FieldSchema, key: string): FieldSchema {
	const out = copy(s) as FieldSchema & Record<string, unknown>;
	if (Array.isArray(out.type) && out.type.includes('string')) out.type = 'string';
	if (out.type === 'string') {
		if (IMAGE.test(key)) out.pattern = '^(/|https://)';
		else if (!out.enum && out['x-widget'] !== 'markdown') {
			out.maxLength = Math.min(Number(out.maxLength ?? 2000), 2000);
		}
	}
	if (out.type === 'array') {
		out.maxItems = Math.min(Number(out.maxItems ?? 48), 48);
		const items = out.items as (FieldSchema & { properties?: Record<string, FieldSchema> }) | undefined;
		if (items?.properties) items.properties = Object.fromEntries(Object.entries(items.properties).map(([k, v]) => [k, propSchema(v, k)]));
	}
	return out;
}

/** A node as the kernel reads it: no empty children, no empty style. */
function strip(n: PageNode): PageNode {
	const out: PageNode = { ...n, props: n.props ?? {} };
	if (out.children?.length) out.children = out.children.map(strip);
	else delete out.children;
	if (out.style && !Object.keys(out.style).length) delete out.style;
	return out;
}

/** A piece type name for a new piece: `lib_` and eight random letters and digits. */
export function newPieceType(): string {
	const chars = 'abcdefghijklmnopqrstuvwxyz0123456789';
	const bytes = crypto.getRandomValues(new Uint8Array(8));
	return `${LIB_PREFIX}p${Array.from(bytes, (b) => chars[b % chars.length]).join('')}`;
}

/** The section keys that keep their names in the tree (`pageOps.ts`). */
const SECTION_KEYS = ['gap', 'width', 'hide_below', 'hide_from'] as const;

/** A page's doc as the kernel's `PageDoc::to_node` builds it: a `page` root holding `section` nodes. */
export function docToNode(doc: Doc): PageNode {
	const children = doc.sections.map((s): PageNode => {
		const style: Record<string, unknown> = {};
		if (s.band) style.surface = s.band;
		if (s.spacing) style.space_block = s.spacing;
		for (const k of SECTION_KEYS) if (s[k]) style[k] = s[k];
		const node: PageNode = { id: s.id ?? '', type: 'section', props: s.anchor ? { anchor: s.anchor } : {} };
		if (Object.keys(style).length) node.style = style;
		node.children = copy(s.blocks ?? []) as PageNode[];
		return node;
	});
	return { id: '', type: 'page', props: {}, children };
}

/** The inverse of `docToNode` (the kernel's `PageDoc::from_node`): a template's body as a new page's doc. */
export function nodeToDoc(root: PageNode): Doc {
	const sections = (root.children ?? []).map((n): DocSection => {
		const s: DocSection = { id: n.id, blocks: copy(n.children ?? []) as PageBlock[] };
		const style = (n.style ?? {}) as Record<string, string>;
		if (n.props?.anchor) s.anchor = String(n.props.anchor);
		if (style.surface) s.band = style.surface;
		if (style.space_block) s.spacing = style.space_block;
		for (const k of SECTION_KEYS) if (style[k]) s[k] = style[k];
		return s;
	});
	return { sections };
}

/** A page template from a page's doc: region `page_template`, no props. */
export function toTemplate(doc: Doc, meta: { type: string; label: string; hint: string }): Piece {
	return {
		type: meta.type,
		version: 1,
		label: meta.label,
		hint: meta.hint,
		description: '',
		region: 'page_template',
		schema: { type: 'object', additionalProperties: false, properties: {} },
		// The root carries an id like any body node (the kernel's tree root has none).
		variants: [{ id: 'default', label: meta.label, body: { ...docToNode(doc), id: 'page' } }],
		slots: [],
		fixtures: [{}]
	};
}

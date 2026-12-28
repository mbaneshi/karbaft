// The page operations the kernel applies (`crates/core/src/site/change.rs`):
// the editor edits its local copy as before and, on save, sends the
// operations that turn the saved page into the edited one. The shared case
// file `crates/core/tests/fixtures/page_ops.json` holds both sides to one
// contract (UI primitives stage 2b, #670).

import { Problem } from '$lib/api';
import { fieldMessage } from '$lib/messages';

export interface PageBlock {
	id: string;
	type: string;
	/** Absent: the type's default layout. */
	variant?: string;
	props: Record<string, unknown>;
	/** Steps of the site's scales (UI primitives stage 3b); absent when none is set. */
	style?: Record<string, unknown>;
	/** What a block that reads shows (stage 4a); absent: its props decide. */
	bind?: Record<string, unknown>;
	/** What a block that acts runs (stage 4b); absent: its props decide. */
	on?: Record<string, unknown>;
	/** The piece version an instance is linked to (stage 5c); absent on any other block. */
	version?: number;
	/** A container's blocks (UI primitives stage 5b); absent on a leaf. */
	children?: PageBlock[];
}

export interface DocSection {
	/** Absent on pages saved before UI stage 2: derived by `withSectionIds`. */
	id?: string;
	band?: string;
	spacing?: string;
	anchor?: string;
	/** Style keys stored flat on a section, each a step name (stage 3b). */
	gap?: string;
	width?: string;
	hide_below?: string;
	hide_from?: string;
	blocks: PageBlock[];
}

/** A section's style keys that keep their names in the tree. */
const SECTION_KEYS = ['gap', 'width', 'hide_below', 'hide_from'] as const;

export interface Doc {
	sections: DocSection[];
}

/** A node as the kernel's `Node` serializes: a section or a block. */
export interface PageNode {
	id: string;
	type: string;
	variant?: string;
	props: Record<string, unknown>;
	style?: Record<string, unknown>;
	bind?: Record<string, unknown>;
	on?: Record<string, unknown>;
	version?: number;
	children?: PageNode[];
}

export type PageOp =
	| { op: 'add'; parent: string; after: string | null; node: PageNode }
	| { op: 'remove'; id: string }
	| { op: 'move'; id: string; parent: string; after: string | null }
	| { op: 'set'; id: string; props: Record<string, unknown> }
	| { op: 'style'; id: string; style: Record<string, unknown> }
	| { op: 'variant'; id: string; variant: string | null }
	| { op: 'bind'; id: string; bind: Record<string, unknown> | null }
	| { op: 'on'; id: string; on: Record<string, unknown> | null }
	| { op: 'unwrap'; id: string }
	| { op: 'wrap'; ids: string[]; node: PageNode }
	| { op: 'pin'; id: string; version: number }
	| { op: 'detach'; id: string };

export const KINDS: PageOp['op'][] = ['add', 'remove', 'move', 'set', 'style', 'variant', 'bind', 'on', 'unwrap', 'wrap', 'pin', 'detach'];

/** The page itself, as a parent. */
const ROOT = '';

/**
 * A copy of `doc` where every section has an id: its own, or
 * `section-<position>`, or `section-<position>-<k>` with the smallest k
 * from 2 when that is taken by an explicit section id or any block id.
 * The rule of the kernel's `node::section_ids`.
 */
export function withSectionIds(doc: Doc): Doc {
	const sections = doc.sections ?? [];
	const taken = new Set<string>(pageBlocks(doc).keys());
	for (const s of sections) if (s.id) taken.add(s.id);
	return {
		...doc,
		sections: sections.map((s, i) => {
			if (s.id) return { ...s };
			const base = `section-${i + 1}`;
			let id = base;
			for (let k = 2; taken.has(id); k++) id = `${base}-${k}`;
			taken.add(id);
			return { ...s, id };
		})
	};
}

/** Every block of a page by id, at any depth, in document order (parents first). */
export function pageBlocks(doc: Doc | undefined): Map<string, PageBlock> {
	const m = new Map<string, PageBlock>();
	const visit = (list: PageBlock[] | undefined) => {
		for (const b of list ?? []) {
			m.set(b.id, b);
			visit(b.children);
		}
	};
	for (const s of doc?.sections ?? []) visit(s.blocks);
	return m;
}

function equal(a: unknown, b: unknown): boolean {
	if (a === b) return true;
	if (typeof a !== 'object' || typeof b !== 'object' || a === null || b === null) return false;
	if (Array.isArray(a) !== Array.isArray(b)) return false;
	const ka = Object.keys(a);
	const kb = Object.keys(b);
	if (ka.length !== kb.length) return false;
	return ka.every((k) => k in b && equal((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k]));
}

/** Changed top-level keys of `after` against `before`; a removed key is null. */
function changed(before: Record<string, unknown>, after: Record<string, unknown>): Record<string, unknown> {
	const out: Record<string, unknown> = {};
	for (const [k, v] of Object.entries(after)) if (v !== undefined && !equal(before[k], v)) out[k] = v;
	for (const k of Object.keys(before)) if (before[k] !== undefined && after[k] === undefined) out[k] = null;
	return out;
}

const sectionProps = (s: DocSection): Record<string, unknown> => (s.anchor ? { anchor: s.anchor } : {});
const sectionStyle = (s: DocSection): Record<string, unknown> => {
	const style: Record<string, unknown> = {};
	if (s.band) style.surface = s.band;
	if (s.spacing) style.space_block = s.spacing;
	for (const k of SECTION_KEYS) if (s[k]) style[k] = s[k];
	return style;
};

function blockNode(b: PageBlock): PageNode {
	const style = b.style && Object.keys(b.style).length ? { style: b.style } : {};
	const bind = b.bind ? { bind: b.bind } : {};
	const on = b.on ? { on: b.on } : {};
	const version = b.version !== undefined ? { version: b.version } : {};
	return { id: b.id, type: b.type, ...(b.variant ? { variant: b.variant } : {}), ...version, props: b.props ?? {}, ...style, ...bind, ...on };
}

function sectionNode(s: DocSection): PageNode {
	const style = sectionStyle(s);
	return { id: s.id ?? '', type: 'section', props: sectionProps(s), ...(Object.keys(style).length ? { style } : {}) };
}

/** A section or a block with its children, as one tree. */
interface Item {
	id: string;
	type: string;
	section?: DocSection;
	block?: PageBlock;
	kids: Item[];
}

const blockItem = (b: PageBlock): Item => ({ id: b.id, type: b.type, block: b, kids: (b.children ?? []).map(blockItem) });
const items = (doc: Doc): Item[] =>
	doc.sections.map((s) => ({ id: s.id!, type: 'section', section: s, kids: (s.blocks ?? []).map(blockItem) }));

/** Each node with its parent's id and its previous sibling's, parents first. */
function* walk(list: Item[], parent = ROOT): Generator<[Item, string, string | null]> {
	for (let i = 0; i < list.length; i++) {
		yield [list[i], parent, i > 0 ? list[i - 1].id : null];
		yield* walk(list[i].kids, list[i].id);
	}
}

/**
 * The operations that turn `before` into `after` on the server; both docs
 * carry section ids (`withSectionIds`). Blocks may hold children at any
 * depth. The order: (1) a `remove` for each node gone or whose type
 * changed, in document order, skipping the nodes inside one removed;
 * (2) walking `after` in document order against a working copy, an `add`
 * for a new node (carrying its new descendants) and a `move` when a node's
 * parent or previous sibling differs; (3) for each node kept, in document
 * order: `variant`, then `style`, then `set`, then `bind` (the whole
 * binding, or null to clear it), then `on` (likewise). A wrap or an unwrap
 * is not inferred: the editor sends those itself (`pageChange`'s journal).
 */
export function diffDoc(before: Doc, after: Doc): PageOp[] {
	const ops: PageOp[] = [];
	const [was, now] = [items(before), items(after)];
	const afterType = new Map<string, string>();
	for (const [n] of walk(now)) afterType.set(n.id, n.type);

	// The working copy: each parent's children, and each node's parent.
	const kids = new Map<string, string[]>([[ROOT, []]]);
	const parentOf = new Map<string, string>();
	const old = new Map<string, Item>();
	for (const [n, parent] of walk(was)) {
		kids.get(parent)!.push(n.id);
		kids.set(n.id, []);
		parentOf.set(n.id, parent);
		old.set(n.id, n);
	}
	const forget = (id: string) => {
		parentOf.delete(id);
		for (const c of kids.get(id) ?? []) forget(c);
		kids.delete(id);
	};
	const drop = (id: string) => {
		const p = parentOf.get(id)!;
		kids.set(
			p,
			kids.get(p)!.filter((x) => x !== id)
		);
		forget(id);
	};
	const put = (id: string, parent: string, after: string | null) => {
		const list = kids.get(parent)!;
		list.splice(after === null ? 0 : list.indexOf(after) + 1, 0, id);
		parentOf.set(id, parent);
	};

	// (1) removes
	const removes = (list: Item[]) => {
		for (const n of list) {
			if (afterType.get(n.id) !== n.type) {
				ops.push({ op: 'remove', id: n.id });
				drop(n.id);
			} else removes(n.kids);
		}
	};
	removes(was);

	// (2) adds and moves
	const added = new Set<string>();
	/** A new node with its new descendants, entered in the working copy. */
	const carry = (n: Item): PageNode => {
		const fresh = n.kids.filter((c) => !parentOf.has(c.id));
		kids.set(
			n.id,
			fresh.map((c) => c.id)
		);
		for (const c of fresh) {
			parentOf.set(c.id, n.id);
			added.add(c.id);
		}
		const children = fresh.map(carry);
		const node = n.section ? sectionNode(n.section) : blockNode(n.block!);
		return children.length ? { ...node, children } : node;
	};
	for (const [n, parent, prev] of walk(now)) {
		if (!parentOf.has(n.id)) {
			const node = carry(n);
			ops.push({ op: 'add', parent, after: prev, node });
			put(n.id, parent, prev);
			added.add(n.id);
			continue;
		}
		const at = parentOf.get(n.id)!;
		const list = kids.get(at)!;
		const k = list.indexOf(n.id);
		if (at !== parent || (k > 0 ? list[k - 1] : null) !== prev) {
			ops.push({ op: 'move', id: n.id, parent, after: prev });
			kids.set(
				at,
				list.filter((x) => x !== n.id)
			);
			put(n.id, parent, prev);
		}
	}

	// (3) variant, style, set, bind, on on each kept node
	for (const [n] of walk(now)) {
		const o = old.get(n.id);
		if (!o || added.has(n.id)) continue;
		if (n.section) {
			const style = changed(sectionStyle(o.section!), sectionStyle(n.section));
			if (Object.keys(style).length) ops.push({ op: 'style', id: n.id, style });
			const props = changed(sectionProps(o.section!), sectionProps(n.section));
			if (Object.keys(props).length) ops.push({ op: 'set', id: n.id, props });
			continue;
		}
		const [w, b] = [o.block!, n.block!];
		if ((w.variant ?? null) !== (b.variant ?? null)) ops.push({ op: 'variant', id: b.id, variant: b.variant ?? null });
		const style = changed(w.style ?? {}, b.style ?? {});
		if (Object.keys(style).length) ops.push({ op: 'style', id: b.id, style });
		const props = changed(w.props ?? {}, b.props ?? {});
		if (Object.keys(props).length) ops.push({ op: 'set', id: b.id, props });
		if (!equal(w.bind ?? null, b.bind ?? null)) ops.push({ op: 'bind', id: b.id, bind: b.bind ?? null });
		if (!equal(w.on ?? null, b.on ?? null)) ops.push({ op: 'on', id: b.id, on: b.on ?? null });
	}
	return ops;
}

/** The list (a section's blocks or a container's children) holding `id`. */
function listOf(doc: Doc, id: string): PageBlock[] | undefined {
	const search = (list: PageBlock[]): PageBlock[] | undefined => {
		for (const b of list) {
			if (b.id === id) return list;
			const found = search(b.children ?? []);
			if (found) return found;
		}
	};
	for (const s of doc.sections) {
		const found = search(s.blocks ?? []);
		if (found) return found;
	}
}

/** A deep copy of JSON data; unlike `structuredClone`, it also copies Svelte's `$state` proxies. */
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v));

/** The block a stored doc holds for a node: `node` without its children. */
function asBlock(node: PageNode): PageBlock {
	const { children: _children, ...rest } = node;
	return { ...rest, props: node.props ?? {} };
}

/**
 * A copy of `doc` with the contiguous siblings `ids` put into `node` (a new,
 * empty container) at the place of the first, as the kernel's `wrap` does.
 * Unchanged when the ids are not contiguous siblings in order.
 */
export function wrapDoc(doc: Doc, ids: string[], node: PageNode): Doc {
	const out = copy(doc);
	const list = ids.length ? listOf(out, ids[0]) : undefined;
	if (!list) return out;
	const k = list.findIndex((b) => b.id === ids[0]);
	if (!ids.every((id, n) => list[k + n]?.id === id)) return out;
	const inside = list.splice(k, ids.length);
	list.splice(k, 0, { ...asBlock(node), children: inside });
	return out;
}

/** A copy of `doc` with the container `id`'s children in its place (the kernel's `unwrap`). */
export function unwrapDoc(doc: Doc, id: string): Doc {
	const out = copy(doc);
	const list = listOf(out, id);
	if (!list) return out;
	const k = list.findIndex((b) => b.id === id);
	list.splice(k, 1, ...(list[k].children ?? []));
	return out;
}

/** A copy of `doc` with the piece instance `id` linked to `version` (the kernel's `pin`). */
export function pinDoc(doc: Doc, id: string, version: number, templated: (type: string) => boolean = () => false): Doc {
	const out = copy(doc);
	const b = listOf(out, id)?.find((x) => x.id === id);
	// Version 1 of a type with a template (a twin's block, stage 5d) is the template: no version.
	if (b && version === 1 && templated(b.type)) delete b.version;
	else if (b) b.version = version;
	return out;
}

/** Applies a journal of wraps, unwraps and pins to `doc`; `templated` as `pinDoc`'s. */
export function replay(doc: Doc, journal: PageOp[], templated?: (type: string) => boolean): Doc {
	const one = (d: Doc, op: PageOp) =>
		op.op === 'wrap' ? wrapDoc(d, op.ids, op.node) : op.op === 'unwrap' ? unwrapDoc(d, op.id) : op.op === 'pin' ? pinDoc(d, op.id, op.version, templated) : d;
	return journal.reduce(one, doc);
}

/**
 * Whether the editor sends `op` (a wrap, an unwrap or a pin) itself: it applies to
 * `saved` (a saved page, or the doc the journal has made so far) as it is,
 * so a wrap names saved blocks that sit there side by side in this order. Any
 * other wrap (of blocks not yet saved, or moved since) is left to the diff:
 * an add of the container, then moves.
 */
export function journalled(saved: PageData | Doc, op: PageOp): boolean {
	const doc = ('sections' in saved ? saved : (saved.doc as Doc | undefined)) as Doc | undefined;
	if (!doc) return false;
	const have = pageBlocks(doc);
	if (op.op === 'wrap') return !have.has(op.node.id) && pageBlocks(wrapDoc(doc, op.ids, op.node)).has(op.node.id);
	if (op.op === 'unwrap') return have.has(op.id);
	// A pin is never seen by the diff (stage 5c-2): kept when it names a saved
	// block (an instance, or a template block converted to its twin, stage 5d).
	if (op.op === 'pin') return have.has(op.id);
	return false;
}

type PageData = Record<string, unknown>;

/** The context key under which the page editor shares its journal. */
export const PAGE_JOURNAL = Symbol('page journal');

/**
 * The wraps, unwraps and pins the outline made on saved blocks since the
 * last save (decision B16), sent before the diff of everything else. One per
 * page editor, shared with the outline through `PAGE_JOURNAL`.
 */
export class PageJournal {
	ops: PageOp[] = [];
	private saved: Doc;
	constructor(saved: Doc = { sections: [] }) {
		this.saved = copy(saved);
	}
	/** Keeps `op` when it names saved blocks only; any other is left to the diff. */
	record(op: PageOp) {
		if (journalled(replay(this.saved, this.ops), op)) this.ops.push(op);
	}
	/** After a load or a save: the saved page is new and nothing is pending. */
	reset(saved: Doc | undefined) {
		this.saved = saved ? copy(saved) : { sections: [] };
		this.ops = [];
	}
}
const FIELDS = ['title', 'slug', 'published'] as const;

/**
 * The input of `page.change` (beside `page_id` and `version`) that turns the
 * saved page into the edited one: the operations, and the page fields that
 * changed, if any. `journal` holds the wraps and unwraps the editor made on
 * saved blocks (decision B16): they go first, then the diff from the saved
 * page with the journal applied.
 */
export function pageChange(saved: PageData, edited: PageData, journal: PageOp[] = []): { ops: PageOp[]; page?: PageData } {
	const doc = (d: unknown) => withSectionIds((d as Doc | undefined) ?? { sections: [] });
	const base = replay(doc(saved.doc), journal);
	const ops = [...journal, ...diffDoc(base, doc(edited.doc))];
	const page = Object.fromEntries(FIELDS.filter((k) => edited[k] !== saved[k]).map((k) => [k, edited[k]]));
	return Object.keys(page).length ? { ops, page } : { ops };
}

/**
 * `page.change` reports the page's own pointers (`/doc/...`, `/title`); the
 * entity form reads them under `/data`, as a whole-page save reports them.
 * Pointers into the operations (`/ops/...`) stay as they are, and so do
 * those the record's own save already wrote under `/data`.
 */
export function asFormProblem(e: unknown): unknown {
	if (!(e instanceof Problem)) return e;
	const rekey = (m?: Record<string, string>) =>
		m && Object.fromEntries(Object.entries(m).map(([k, v]) => [/^\/(ops|data)(\/|$)/.test(k) ? k : `/data${k}`, v]));
	return new Problem({
		status: e.status,
		title: e.title,
		detail: e.detail,
		code: e.code,
		errors: rekey(e.errors),
		error_codes: rekey(e.error_codes),
		current_version: e.current_version,
		left: e.left
	});
}

/** Why a proposal's approval refused a veil, and on which box; null for any other refusal. */
export function refusedVeil(
	e: Problem,
	ops: { input: Record<string, unknown> }[] = [],
	changes: { page_id: string; after: unknown }[] = []
): string | null {
	const found = Object.entries(e.error_codes ?? {}).find(([, code]) => code.startsWith('contrast.use.'));
	if (!found) return null;
	const [, n = '', path = ''] = /^\/ops\/(\d+)\/input\/data\/(.*)\/style\/scrim$/.exec(found[0]) ?? [];
	const input = ops[Number(n)]?.input;
	const page = input?.page_id ?? input?.id ?? `new-${n}`;
	const after = changes.find((c) => c.page_id === page)?.after;
	const box = path.split('/').reduce<unknown>((at, key) => (at as Record<string, unknown> | undefined)?.[key], after);
	const id = (box as { id?: string } | undefined)?.id;
	return fieldMessage(found[1]) + (id ? ` (${id})` : '');
}

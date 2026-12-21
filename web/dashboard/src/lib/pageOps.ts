// The page operations the kernel applies (`crates/core/src/site/change.rs`):
// the editor edits its local copy as before and, on save, sends the
// operations that turn the saved page into the edited one. The shared case
// file `crates/core/tests/fixtures/page_ops.json` holds both sides to one
// contract (UI primitives stage 2b, #670).

import { Problem } from '$lib/api';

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
	| { op: 'wrap'; ids: string[]; node: PageNode };

export const KINDS: PageOp['op'][] = ['add', 'remove', 'move', 'set', 'style', 'variant', 'bind', 'on', 'unwrap', 'wrap'];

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
	const taken = new Set<string>();
	for (const s of sections) {
		if (s.id) taken.add(s.id);
		for (const b of s.blocks ?? []) taken.add(b.id);
	}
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

/** Every block of a page by id, in document order. */
export function pageBlocks(doc: Doc | undefined): Map<string, PageBlock> {
	const m = new Map<string, PageBlock>();
	for (const s of doc?.sections ?? []) for (const b of s.blocks ?? []) m.set(b.id, b);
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
	return { id: b.id, type: b.type, ...(b.variant ? { variant: b.variant } : {}), props: b.props ?? {}, ...style, ...bind, ...on };
}

function sectionNode(s: DocSection, blocks: PageBlock[]): PageNode {
	const style = sectionStyle(s);
	return {
		id: s.id ?? '',
		type: 'section',
		props: sectionProps(s),
		...(Object.keys(style).length ? { style } : {}),
		...(blocks.length ? { children: blocks.map(blockNode) } : {})
	};
}

/**
 * The operations that turn `before` into `after` on the server; both docs
 * carry section ids (`withSectionIds`). The order: (1) a `remove` for each
 * node gone or whose type changed, in document order, skipping one whose
 * parent goes too; (2) walking `after` in document order against a working
 * copy, an `add` for a new node (a new section carries its new blocks) and
 * a `move` when a node's parent or previous sibling differs; (3) for each
 * node kept, in document order: `variant`, then `style`, then `set`, then
 * `bind` (the whole binding, or null to clear it), then `on` (likewise).
 */
export function diffDoc(before: Doc, after: Doc): PageOp[] {
	const ops: PageOp[] = [];
	const afterType = new Map<string, string>();
	for (const s of after.sections) {
		afterType.set(s.id!, 'section');
		for (const b of s.blocks) afterType.set(b.id, b.type);
	}

	// The working copy: each parent's children, and each node's parent.
	const kids = new Map<string, string[]>([[ROOT, []]]);
	const parentOf = new Map<string, string>();
	const beforeSection = new Map<string, DocSection>();
	const beforeBlock = new Map<string, PageBlock>();
	for (const s of before.sections) {
		kids.get(ROOT)!.push(s.id!);
		parentOf.set(s.id!, ROOT);
		kids.set(s.id!, s.blocks.map((b) => b.id));
		beforeSection.set(s.id!, s);
		for (const b of s.blocks) {
			parentOf.set(b.id, s.id!);
			beforeBlock.set(b.id, b);
		}
	}
	const drop = (id: string) => {
		const p = parentOf.get(id)!;
		kids.set(
			p,
			kids.get(p)!.filter((x) => x !== id)
		);
		parentOf.delete(id);
		for (const c of kids.get(id) ?? []) parentOf.delete(c);
		kids.delete(id);
	};
	const put = (id: string, parent: string, after: string | null) => {
		const list = kids.get(parent)!;
		list.splice(after === null ? 0 : list.indexOf(after) + 1, 0, id);
		parentOf.set(id, parent);
	};

	// (1) removes
	for (const s of before.sections) {
		if (afterType.get(s.id!) !== 'section') {
			ops.push({ op: 'remove', id: s.id! });
			drop(s.id!);
			continue;
		}
		for (const b of s.blocks) {
			if (afterType.get(b.id) !== b.type) {
				ops.push({ op: 'remove', id: b.id });
				drop(b.id);
			}
		}
	}

	// (2) adds and moves
	const added = new Set<string>();
	const place = (id: string, parent: string, prev: string | null, node: () => PageNode, carried: string[]) => {
		if (!parentOf.has(id)) {
			ops.push({ op: 'add', parent, after: prev, node: node() });
			put(id, parent, prev);
			added.add(id);
			if (parent === ROOT) kids.set(id, [...carried]);
			for (const c of carried) {
				parentOf.set(c, id);
				added.add(c);
			}
			return;
		}
		const now = parentOf.get(id)!;
		const list = kids.get(now)!;
		const at = list.indexOf(id);
		if (now !== parent || (at > 0 ? list[at - 1] : null) !== prev) {
			ops.push({ op: 'move', id, parent, after: prev });
			kids.set(
				now,
				list.filter((x) => x !== id)
			);
			put(id, parent, prev);
		}
	};
	after.sections.forEach((s, i) => {
		const fresh = s.blocks.filter((b) => !parentOf.has(b.id));
		const prev = i > 0 ? after.sections[i - 1].id! : null;
		place(s.id!, ROOT, prev, () => sectionNode(s, fresh), fresh.map((b) => b.id));
		s.blocks.forEach((b, j) => place(b.id, s.id!, j > 0 ? s.blocks[j - 1].id : null, () => blockNode(b), []));
	});

	// (3) variant, style, set on each kept node
	for (const s of after.sections) {
		const old = beforeSection.get(s.id!);
		if (old && !added.has(s.id!)) {
			const style = changed(sectionStyle(old), sectionStyle(s));
			if (Object.keys(style).length) ops.push({ op: 'style', id: s.id!, style });
			const props = changed(sectionProps(old), sectionProps(s));
			if (Object.keys(props).length) ops.push({ op: 'set', id: s.id!, props });
		}
		for (const b of s.blocks) {
			const was = beforeBlock.get(b.id);
			if (!was || added.has(b.id)) continue;
			if ((was.variant ?? null) !== (b.variant ?? null)) ops.push({ op: 'variant', id: b.id, variant: b.variant ?? null });
			const style = changed(was.style ?? {}, b.style ?? {});
			if (Object.keys(style).length) ops.push({ op: 'style', id: b.id, style });
			const props = changed(was.props ?? {}, b.props ?? {});
			if (Object.keys(props).length) ops.push({ op: 'set', id: b.id, props });
			if (!equal(was.bind ?? null, b.bind ?? null)) ops.push({ op: 'bind', id: b.id, bind: b.bind ?? null });
			if (!equal(was.on ?? null, b.on ?? null)) ops.push({ op: 'on', id: b.id, on: b.on ?? null });
		}
	}
	return ops;
}

type PageData = Record<string, unknown>;
const FIELDS = ['title', 'slug', 'published'] as const;

/**
 * The input of `page.change` (beside `page_id` and `version`) that turns the
 * saved page into the edited one: the operations, and the page fields that
 * changed, if any.
 */
export function pageChange(saved: PageData, edited: PageData): { ops: PageOp[]; page?: PageData } {
	const doc = (d: unknown) => withSectionIds((d as Doc | undefined) ?? { sections: [] });
	const ops = diffDoc(doc(saved.doc), doc(edited.doc));
	const page = Object.fromEntries(FIELDS.filter((k) => edited[k] !== saved[k]).map((k) => [k, edited[k]]));
	return Object.keys(page).length ? { ops, page } : { ops };
}

/**
 * `page.change` reports the page's own pointers (`/doc/...`, `/title`); the
 * entity form reads them under `/data`, as a whole-page save reports them.
 * Pointers into the operations (`/ops/...`) stay as they are.
 */
export function asFormProblem(e: unknown): unknown {
	if (!(e instanceof Problem)) return e;
	const rekey = (m?: Record<string, string>) =>
		m && Object.fromEntries(Object.entries(m).map(([k, v]) => [k.startsWith('/ops') ? k : `/data${k}`, v]));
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

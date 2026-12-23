/**
 * The carousel screen's model (a page of a template is `template.ts`): a list of pages, each a title, a body and a
 * background colour, read from a composition and written back as ops.
 *
 * In the document a page's title sits on the track `title`, its body on the
 * track `body`, and the background is a prop of the title item. The screen
 * never rewrites the document: it sends the smallest list of ops that turns
 * the pages it loaded into the pages on screen, and the server applies them
 * as a whole on the version this screen last saw.
 */

import { contentOf, emptyPage, type Filled, filledOf, propsOf, type TemplateContent } from './template';

export interface Item {
	id: string;
	at: { page: number } | { start: number; duration: number };
	content: { type: 'text'; text: string } | { type: 'media'; asset: string } | TemplateContent;
	props?: Record<string, unknown>;
}
export interface Track {
	id: string;
	kind: 'visual' | 'audio';
	items: Item[];
}
export interface Composition {
	format: number;
	kind: 'paged' | 'timed';
	canvas?: { width: number; height: number };
	tracks: Track[];
}
export type Op = Record<string, unknown> & { op: string };

export interface Page {
	/**
	 * The page's identity on this screen, unique among the pages and unchanged
	 * by a save. It is never sent: item ids are made by `withIds`.
	 */
	key: string;
	title: string;
	body: string;
	/** `#rrggbb`. */
	background: string;
	/** The ids of the stored items; absent until the page is saved. */
	titleId?: string;
	bodyId?: string;
	/** Set on a page made from a template; its one item is `titleId`, on the title track. */
	tpl?: Filled;
}

export const TITLE_TRACK = 'title';
export const BODY_TRACK = 'body';
/** What the server draws behind a page that names no background (`present.rs`). */
export const SERVER_BACKGROUND = '#ffffff';
/** The colour of the first page of a new carousel. */
export const FIRST_BACKGROUND = '#0f766e';
/** The document's own limit (`limits::PAGES`). */
export const MAX_PAGES = 20;
/** The document's limit on an id (`limits::ID_LEN`). */
const ID_LEN = 64;

const HEX = /^#[0-9a-fA-F]{6}$/;
export const isColor = (s: string) => HEX.test(s);

/** The site's primary and accent colours as swatches, leaving out what is not `#rrggbb`. */
export const brandColours = (colors: { primary: string; accent: string } | null, labels: [string, string]) =>
	colors
		? [colors.primary, colors.accent].map((hex, n) => ({ label: labels[n], hex })).filter((c) => isColor(c.hex))
		: [];

/** White on a dark background, near-black on a light one. */
export function inkOn(background: string): string {
	if (!isColor(background)) return '#ffffff';
	const n = parseInt(background.slice(1), 16);
	const [r, g, b] = [n >> 16, (n >> 8) & 255, n & 255];
	return (r * 299 + g * 587 + b * 114) / 1000 > 150 ? '#111827' : '#ffffff';
}

const pageOf = (i: Item) => ('page' in i.at ? i.at.page : -1);
const textOf = (i?: Item) => (i && i.content.type === 'text' ? i.content.text : '');

/** True when the carousel is made of template pages. */
export const isTemplate = (doc: Composition) => doc.tracks.some((t) => t.items.some((i) => i.content.type === 'template'));

/**
 * True when this screen can edit the document: paged, only the two tracks it
 * knows, only text on them, and one item a page on each.
 */
export function editable(doc: Composition): boolean {
	if (isTemplate(doc)) {
		const items = doc.tracks.flatMap((t) => t.items.map((i) => ({ t, i })));
		return (
			doc.kind === 'paged' &&
			items.every(({ t, i }) => t.id === TITLE_TRACK && i.content.type === 'template' && filledOf(i.content) !== null) &&
			new Set(items.map(({ i }) => pageOf(i))).size === items.length
		);
	}
	return (
		doc.kind === 'paged' &&
		doc.tracks.every((t) => {
			const pages = t.items.map(pageOf);
			return (
				(t.id === TITLE_TRACK || t.id === BODY_TRACK) &&
				t.items.every((i) => i.content.type === 'text') &&
				new Set(pages).size === pages.length
			);
		})
	);
}

/**
 * The background the server draws for a page: the first item of the page
 * that names one, lowest track first; white when none does.
 */
function backgroundOf(doc: Composition, page: number): string {
	for (const t of doc.tracks) {
		for (const i of t.items) {
			const bg = i.props?.background;
			if (pageOf(i) === page && typeof bg === 'string' && isColor(bg)) return bg.toLowerCase();
		}
	}
	return SERVER_BACKGROUND;
}

/** The pages of a stored composition, in order. A page number nothing sits on is an empty page. */
export function pagesOf(doc: Composition): Page[] {
	const on = (track: string) => new Map((doc.tracks.find((t) => t.id === track)?.items ?? []).map((i) => [pageOf(i), i]));
	const titles = on(TITLE_TRACK);
	const bodies = on(BODY_TRACK);
	const count = Math.max(-1, ...titles.keys(), ...bodies.keys()) + 1;
	return Array.from({ length: count }, (_, n) => {
		const t = titles.get(n);
		const b = bodies.get(n);
		const tpl = t?.content.type === 'template' ? filledOf(t.content, t.props) : null;
		if (t && tpl) return { key: `t:${t.id}`, title: '', body: '', background: SERVER_BACKGROUND, titleId: t.id, tpl };
		return {
			// Ids are unique in a document, and the prefix names which id it is.
			key: t ? `t:${t.id}` : b ? `b:${b.id}` : `gap:${n}`,
			title: textOf(t),
			body: textOf(b),
			background: backgroundOf(doc, n),
			titleId: t?.id,
			bodyId: b?.id
		};
	});
}

/** A new page after `pages`, in the colour of the last one. `unique` tells it from every other new page. */
export function newPage(pages: Page[], unique: string): Page {
	if (pages.some((p) => p.tpl)) return { key: `new:${unique}`, title: '', body: '', background: SERVER_BACKGROUND, tpl: emptyPage() };
	return { key: `new:${unique}`, title: '', body: '', background: pages.at(-1)?.background ?? FIRST_BACKGROUND };
}

/**
 * `pages` with an id for every item that has none yet. A new id is free in
 * the whole document and among the pages; the same input gives the same ids,
 * so what was sent and what is then held as stored agree.
 */
export function withIds(doc: Composition, pages: Page[]): Page[] {
	const taken = new Set<string>();
	for (const t of doc.tracks) {
		taken.add(t.id);
		for (const i of t.items) taken.add(i.id);
	}
	for (const p of pages) {
		if (p.titleId) taken.add(p.titleId);
		if (p.bodyId) taken.add(p.bodyId);
	}
	const fresh = (prefix: string, p: Page, n: number) => {
		const stem = p.key.replace(/^[a-z]+:/, '').replace(/[^A-Za-z0-9_-]/g, '');
		const base = stem && stem.length + 12 <= ID_LEN ? `${prefix}-${stem}` : `${prefix}-p${n}`;
		let id = base;
		for (let k = 2; taken.has(id); k++) id = `${base}-${k}`;
		taken.add(id);
		return id;
	};
	return pages.map((p, n) => ({ ...p, titleId: p.titleId ?? fresh('t', p, n), bodyId: p.tpl ? undefined : (p.bodyId ?? fresh('b', p, n)) }));
}

/** `doc` with the two tracks this screen writes, as it stands after a save. */
export function withTracks(doc: Composition): Composition {
	const missing = [TITLE_TRACK, BODY_TRACK].filter((id) => !doc.tracks.some((t) => t.id === id));
	return isTemplate(doc) || missing.length === 0 ? doc : { ...doc, tracks: [...doc.tracks, ...missing.map((id) => ({ id, kind: 'visual' as const, items: [] }))] };
}

/**
 * The ops that turn the stored pages (`before`, as `pagesOf` read them) into
 * `after`. Empty when nothing changed. The order inside the list does not
 * matter to the result: the server checks the rules once, at the end.
 * `withIds(doc, after)` is what `after` looks like once these ops are stored.
 */
export function opsFor(doc: Composition, before: Page[], after: Page[]): Op[] {
	const ops: Op[] = [];
	const needed = isTemplate(doc) ? [TITLE_TRACK] : [TITLE_TRACK, BODY_TRACK];
	for (const track of needed) {
		if (!doc.tracks.some((t) => t.id === track)) ops.push({ op: 'add_track', id: track, kind: 'visual' });
	}
	const kept = new Set(after.map((p) => p.key));
	for (const p of before) {
		if (kept.has(p.key)) continue;
		if (p.titleId) ops.push({ op: 'remove_item', id: p.titleId });
		if (p.bodyId) ops.push({ op: 'remove_item', id: p.bodyId });
	}
	const was = new Map(before.map((p, n) => [p.key, { p, n }]));
	const named = withIds(doc, after);
	after.forEach((p, n) => {
		const old = was.get(p.key);
		if (p.tpl) {
			const id = named[n].titleId!;
			const content = contentOf(p.tpl);
			if (!p.titleId) {
				ops.push({ op: 'add_item', track: TITLE_TRACK, item: { id, at: { page: n }, content, props: propsOf(p.tpl) } });
				return;
			}
			if (old && old.n !== n) ops.push({ op: 'place_item', id, at: { page: n } });
			const oldTpl = old?.p.tpl;
			if (!oldTpl) return;
			if (JSON.stringify(content) !== JSON.stringify(contentOf(oldTpl))) ops.push({ op: 'set_content', id, content });
			if (JSON.stringify(propsOf(p.tpl)) !== JSON.stringify(propsOf(oldTpl))) ops.push({ op: 'set_props', id, set: propsOf(p.tpl) });
			return;
		}
		const background = p.background.toLowerCase();
		const ink = inkOn(background);
		const recoloured = !old || old.p.background.toLowerCase() !== background;
		const one = (role: 'title' | 'body', track: string, stored: string | undefined, id: string, text: string, oldText: string) => {
			const props = role === 'title' ? { role, background, color: ink } : { role, color: ink };
			if (!stored) {
				ops.push({ op: 'add_item', track, item: { id, at: { page: n }, content: { type: 'text', text }, props } });
				return;
			}
			if (old && old.n !== n) ops.push({ op: 'place_item', id, at: { page: n } });
			if (text !== oldText) ops.push({ op: 'set_content', id, content: { type: 'text', text } });
			// The page's background lives on the title alone: one on the body would be read first or second by track order.
			if (recoloured) ops.push(role === 'title' ? { op: 'set_props', id, set: props } : { op: 'set_props', id, set: props, remove: ['background'] });
		};
		one('title', TITLE_TRACK, p.titleId, named[n].titleId!, p.title, old?.p.title ?? '');
		one('body', BODY_TRACK, p.bodyId, named[n].bodyId!, p.body, old?.p.body ?? '');
	});
	return ops;
}

/**
 * What this screen knows of a page's picture: the picture is asked for again
 * only when this changes, so an edit of one page draws that page alone.
 */
export const stampOf = (p: Page, load: number) => JSON.stringify([load, p.background.toLowerCase(), p.title, p.body, p.tpl]);

/** The address of a page's server-drawn picture; it stays the same, and the browser revalidates by its tag. */
export const previewPath = (id: string, page: number) => `/v1/studio/compositions/${encodeURIComponent(id)}/pages/${page}/preview`;

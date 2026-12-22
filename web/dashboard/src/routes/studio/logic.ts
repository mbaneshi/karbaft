/**
 * The carousel screen's model: a list of pages, each a title, a body and a
 * background colour, read from a composition and written back as ops.
 *
 * In the document a page's title sits on the track `title`, its body on the
 * track `body`, and the background is a prop of the title item. The screen
 * never rewrites the document: it sends the smallest list of ops that turns
 * the pages it loaded into the pages on screen, and the server applies them
 * as a whole on the version this screen last saw.
 */

export interface Item {
	id: string;
	at: { page: number } | { start: number; duration: number };
	content: { type: 'text'; text: string } | { type: 'media'; asset: string } | { type: 'template'; template: string };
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
	/** Stable across saves: the stored item ids are `t-<key>` and `b-<key>`. A new page gets a fresh one. */
	key: string;
	title: string;
	body: string;
	/** `#rrggbb`. */
	background: string;
	/** The ids of the stored items; absent until the page is saved. */
	titleId?: string;
	bodyId?: string;
}

export const TITLE_TRACK = 'title';
export const BODY_TRACK = 'body';
export const DEFAULT_BACKGROUND = '#0f766e';
/** The document's own limit (`limits::PAGES`). */
export const MAX_PAGES = 100;

const HEX = /^#[0-9a-fA-F]{6}$/;
export const isColor = (s: string) => HEX.test(s);

/** White on a dark background, near-black on a light one. */
export function inkOn(background: string): string {
	if (!isColor(background)) return '#ffffff';
	const n = parseInt(background.slice(1), 16);
	const [r, g, b] = [n >> 16, (n >> 8) & 255, n & 255];
	return (r * 299 + g * 587 + b * 114) / 1000 > 150 ? '#111827' : '#ffffff';
}

const pageOf = (i: Item) => ('page' in i.at ? i.at.page : -1);
const textOf = (i?: Item) => (i && i.content.type === 'text' ? i.content.text : '');

/** True when this screen can edit the document: paged, and only text on the two tracks it knows. */
export function editable(doc: Composition): boolean {
	return (
		doc.kind === 'paged' &&
		doc.tracks.every((t) => (t.id === TITLE_TRACK || t.id === BODY_TRACK) && t.items.every((i) => i.content.type === 'text'))
	);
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
		const bg = t?.props?.background ?? b?.props?.background;
		return {
			key: (t?.id ?? b?.id)?.replace(/^[tb]-/, '') ?? `gap-${n}`,
			title: textOf(t),
			body: textOf(b),
			background: typeof bg === 'string' && isColor(bg) ? bg.toLowerCase() : DEFAULT_BACKGROUND,
			titleId: t?.id,
			bodyId: b?.id
		};
	});
}

/** A new page after `pages`, in the colour of the last one. `id` makes its ids (letters, digits, `-`, `_`). */
export function newPage(pages: Page[], id: string): Page {
	return { key: id, title: '', body: '', background: pages.at(-1)?.background ?? DEFAULT_BACKGROUND };
}

/**
 * The ops that turn the stored pages (`before`, as `pagesOf` read them) into
 * `after`. Empty when nothing changed. The order inside the list does not
 * matter to the result: the server checks the rules once, at the end.
 */
export function opsFor(doc: Composition, before: Page[], after: Page[]): Op[] {
	const ops: Op[] = [];
	for (const track of [TITLE_TRACK, BODY_TRACK]) {
		if (!doc.tracks.some((t) => t.id === track)) ops.push({ op: 'add_track', id: track, kind: 'visual' });
	}
	const kept = new Set(after.map((p) => p.key));
	for (const p of before) {
		if (kept.has(p.key)) continue;
		if (p.titleId) ops.push({ op: 'remove_item', id: p.titleId });
		if (p.bodyId) ops.push({ op: 'remove_item', id: p.bodyId });
	}
	const was = new Map(before.map((p, n) => [p.key, { p, n }]));
	after.forEach((p, n) => {
		const old = was.get(p.key);
		const background = p.background.toLowerCase();
		const ink = inkOn(background);
		const item = (id: string, role: 'title' | 'body', text: string) => ({
			id,
			at: { page: n },
			content: { type: 'text', text },
			props: role === 'title' ? { role, background, color: ink } : { role, color: ink }
		});
		const one = (id: string | undefined, role: 'title' | 'body', track: string, text: string, oldText: string) => {
			if (!id) {
				ops.push({ op: 'add_item', track, item: item(`${role === 'title' ? 't' : 'b'}-${p.key}`, role, text) });
				return;
			}
			if (old && old.n !== n) ops.push({ op: 'place_item', id, at: { page: n } });
			if (text !== oldText) ops.push({ op: 'set_content', id, content: { type: 'text', text } });
			if (old && old.p.background.toLowerCase() !== background) {
				ops.push({ op: 'set_props', id, set: role === 'title' ? { role, background, color: ink } : { role, color: ink } });
			}
		};
		one(p.titleId, 'title', TITLE_TRACK, p.title, old?.p.title ?? '');
		one(p.bodyId, 'body', BODY_TRACK, p.body, old?.p.body ?? '');
	});
	return ops;
}

/** The address of a page's server-drawn picture; `version` only breaks the browser's cache. */
export const previewPath = (id: string, page: number, version: number) =>
	`/v1/studio/compositions/${encodeURIComponent(id)}/pages/${page}/preview?v=${version}`;

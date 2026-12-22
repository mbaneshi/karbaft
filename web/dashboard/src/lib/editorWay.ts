/**
 * Which way into a page editor is shown first. The chat only where the
 * assistant can answer on this site; a person's last choice wins where that
 * way is available.
 */
export type EditorWay = 'talk' | 'form';

const KEY = 'karb.editor.way';

export function openingWay(assistant: boolean, remembered: EditorWay | null): EditorWay {
	if (!assistant) return 'form';
	return remembered ?? 'talk';
}

export function rememberedWay(): EditorWay | null {
	try {
		const v = localStorage.getItem(KEY);
		return v === 'talk' || v === 'form' ? v : null;
	} catch {
		return null; // storage switched off
	}
}

export function rememberWay(way: EditorWay): void {
	try {
		localStorage.setItem(KEY, way);
	} catch {
		// nothing to remember it in
	}
}

/** The public address of a published record, for the types that have a page of their own. */
export function publicPath(type: string, data: Record<string, unknown>): string | null {
	const slug = typeof data.slug === 'string' ? data.slug : '';
	if (!slug) return null;
	if (type === 'page') return `/${encodeURIComponent(slug)}`;
	if (type === 'post') return `/blog/${encodeURIComponent(slug)}`;
	return null;
}

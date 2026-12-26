import type { TranslationRow } from '$lib/api/translations';

/** Rows a translator works on: orphans have no base text to translate. */
export const editable = (rows: TranslationRow[]) => rows.filter((r) => r.state !== 'orphan');

/** Translated fields out of all, for the progress line; a stale one still shows its translation. */
export function progress(rows: TranslationRow[]): { done: number; total: number } {
	const r = editable(rows);
	return { done: r.filter((x) => x.state !== 'missing').length, total: r.length };
}

/** What to send to `translation.set`: only the fields whose draft differs from the stored text. */
export function changes(rows: TranslationRow[], drafts: Record<string, string>): Record<string, string> {
	const out: Record<string, string> = {};
	for (const r of editable(rows)) {
		if (!(r.path in drafts)) continue;
		const draft = drafts[r.path].trim();
		if (draft !== (r.text ?? '')) out[r.path] = draft;
	}
	return out;
}

/** A readable name for a field path, for the translator: «عنوان صفحه», «بلوک hero: title», … */
export function pathLabel(path: string, names: { title: string; block: (id: string, prop: string) => string; item: (id: string, list: string, prop: string) => string; other: (p: string) => string }): string {
	if (path === 'title') return names.title;
	const item = /^block:([^/]+)\/([^/]+)\/([^/#]+)#/.exec(path);
	if (item) return names.item(item[1], item[2], item[3]);
	const block = /^block:([^/]+)\/(.+)$/.exec(path);
	if (block) return names.block(block[1], block[2]);
	return names.other(path);
}

/** Text direction of a language's field. */
export const dirOf = (lang: string): 'rtl' | 'ltr' => (lang === 'en' || lang === 'pt' ? 'ltr' : 'rtl');

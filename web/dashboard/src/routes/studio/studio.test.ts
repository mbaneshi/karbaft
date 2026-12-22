import { describe, expect, it } from 'vitest';
import { type Composition, editable, inkOn, newPage, opsFor, pagesOf, previewPath } from './logic';

const text = (id: string, page: number, t: string, props: Record<string, unknown> = {}) => ({
	id,
	at: { page },
	content: { type: 'text' as const, text: t },
	props
});

const doc = (): Composition => ({
	format: 1,
	kind: 'paged',
	canvas: { width: 1080, height: 1350 },
	tracks: [
		{ id: 'title', kind: 'visual', items: [text('t-a', 0, 'یک', { role: 'title', background: '#0F766E' }), text('t-b', 1, 'دو', { role: 'title', background: '#ffffff' })] },
		{ id: 'body', kind: 'visual', items: [text('b-a', 0, 'بدنهٔ یک'), text('b-b', 1, 'بدنهٔ دو')] }
	]
});

describe('the carousel model', () => {
	it('reads pages in order, with their colours', () => {
		const pages = pagesOf(doc());
		expect(pages.map((p) => [p.title, p.body, p.background])).toEqual([
			['یک', 'بدنهٔ یک', '#0f766e'],
			['دو', 'بدنهٔ دو', '#ffffff']
		]);
		expect(pages[0].titleId).toBe('t-a');
		expect(pages[1].bodyId).toBe('b-b');
	});

	it('an empty composition has no pages, and no change means no ops', () => {
		const empty: Composition = { format: 1, kind: 'paged', tracks: [{ id: 'title', kind: 'visual', items: [] }, { id: 'body', kind: 'visual', items: [] }] };
		expect(pagesOf(empty)).toEqual([]);
		const pages = pagesOf(doc());
		expect(opsFor(doc(), pages, pages)).toEqual([]);
	});

	it('a new page is two items, in the colour of the page before it', () => {
		const before = pagesOf(doc());
		const after = [...before, newPage(before, 'k3')];
		expect(after[2].background).toBe('#ffffff');
		expect(opsFor(doc(), before, after)).toEqual([
			{ op: 'add_item', track: 'title', item: { id: 't-k3', at: { page: 2 }, content: { type: 'text', text: '' }, props: { role: 'title', background: '#ffffff', color: '#111827' } } },
			{ op: 'add_item', track: 'body', item: { id: 'b-k3', at: { page: 2 }, content: { type: 'text', text: '' }, props: { role: 'body', color: '#111827' } } }
		]);
	});

	it('an edit of one text is one op', () => {
		const before = pagesOf(doc());
		const after = before.map((p, n) => (n === 1 ? { ...p, body: 'تازه' } : p));
		expect(opsFor(doc(), before, after)).toEqual([{ op: 'set_content', id: 'b-b', content: { type: 'text', text: 'تازه' } }]);
	});

	it('a new background moves the text colour with it', () => {
		const before = pagesOf(doc());
		const after = before.map((p, n) => (n === 1 ? { ...p, background: '#111111' } : p));
		expect(opsFor(doc(), before, after)).toEqual([
			{ op: 'set_props', id: 't-b', set: { role: 'title', background: '#111111', color: '#ffffff' } },
			{ op: 'set_props', id: 'b-b', set: { role: 'body', color: '#ffffff' } }
		]);
	});

	it('removing a page removes its items and moves the later pages up', () => {
		const before = pagesOf(doc());
		expect(opsFor(doc(), before, [before[1]])).toEqual([
			{ op: 'remove_item', id: 't-a' },
			{ op: 'remove_item', id: 'b-a' },
			{ op: 'place_item', id: 't-b', at: { page: 0 } },
			{ op: 'place_item', id: 'b-b', at: { page: 0 } }
		]);
	});

	it('a document without the two tracks gets them', () => {
		const bare: Composition = { format: 1, kind: 'paged', canvas: { width: 10, height: 10 }, tracks: [] };
		const ops = opsFor(bare, [], [newPage([], 'k1')]);
		expect(ops.slice(0, 2)).toEqual([
			{ op: 'add_track', id: 'title', kind: 'visual' },
			{ op: 'add_track', id: 'body', kind: 'visual' }
		]);
		expect(ops).toHaveLength(4);
	});

	it('knows what it can edit', () => {
		expect(editable(doc())).toBe(true);
		expect(editable({ ...doc(), kind: 'timed' })).toBe(false);
		const media = doc();
		media.tracks[0].items[0].content = { type: 'media', asset: 'f1' } as never;
		expect(editable(media)).toBe(false);
	});

	it('picks readable text for a background', () => {
		expect(inkOn('#0f766e')).toBe('#ffffff');
		expect(inkOn('#fde68a')).toBe('#111827');
	});

	it('a preview address names the page and carries the version', () => {
		expect(previewPath('abc', 2, 7)).toBe('/v1/studio/compositions/abc/pages/2/preview?v=7');
	});
});

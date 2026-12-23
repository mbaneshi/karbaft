import { describe, expect, it } from 'vitest';
import { brandColours, type Composition, editable, inkOn, MAX_PAGES, newPage, opsFor, pagesOf, previewPath, stampOf, withIds, withTracks } from './logic';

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

	it('a page that names no background shows what the server draws: white', () => {
		const plain = doc();
		plain.tracks[0].items[0].props = { role: 'title' };
		expect(pagesOf(plain)[0].background).toBe('#ffffff');
	});

	it('reads the background as the server does: the lowest track that names one', () => {
		const d = doc();
		d.tracks.reverse(); // body below title
		d.tracks[0].items[0].props = { background: '#123456' };
		expect(pagesOf(d)[0].background).toBe('#123456');
		// Recolouring that page takes the body's own background away.
		const before = pagesOf(d);
		const after = before.map((p, n) => (n === 0 ? { ...p, background: '#000000' } : p));
		expect(opsFor(d, before, after)).toContainEqual({ op: 'set_props', id: 'b-a', set: { role: 'body', color: '#ffffff' }, remove: ['background'] });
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

	it('page keys and new ids never collide, whatever ids the document holds', () => {
		// Ids `x` and `t-x` side by side: two pages, two keys.
		const odd: Composition = {
			format: 1,
			kind: 'paged',
			canvas: { width: 10, height: 10 },
			tracks: [
				{ id: 'title', kind: 'visual', items: [text('x', 0, 'الف'), text('t-x', 1, 'ب')] },
				{ id: 'body', kind: 'visual', items: [text('b-x', 2, 'ج')] }
			]
		};
		const pages = pagesOf(odd);
		expect(new Set(pages.map((p) => p.key)).size).toBe(3);
		// The new ids are free in the document and among themselves.
		const named = withIds(odd, [...pages, newPage(pages, 'x')]);
		const ids = named.flatMap((p) => [p.titleId, p.bodyId]);
		expect(new Set(ids).size).toBe(ids.length);
		expect(ids.filter((i) => i === 'x' || i === 't-x' || i === 'b-x')).toHaveLength(3);
		// And they are the ids the ops carry.
		const added = opsFor(odd, pages, [...pages, newPage(pages, 'x')])
			.filter((o) => o.op === 'add_item')
			.map((o) => (o.item as { id: string }).id);
		expect(added.every((i) => ids.includes(i))).toBe(true);
		expect(new Set(added).size).toBe(added.length);
	});

	it('what was sent, with its ids, is what is stored: a second save sends nothing', () => {
		const before = pagesOf(doc());
		const sent = [...before, newPage(before, 'k3')];
		const stored = withIds(doc(), sent);
		expect(stored[2].key).toBe(sent[2].key);
		expect(opsFor(withTracks(doc()), stored, stored)).toEqual([]);
		// An edit of the new page afterwards is an edit, not a second add.
		const edited = stored.map((p, n) => (n === 2 ? { ...p, title: 'سه' } : p));
		expect(opsFor(withTracks(doc()), stored, edited)).toEqual([{ op: 'set_content', id: 't-k3', content: { type: 'text', text: 'سه' } }]);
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
			{ op: 'set_props', id: 'b-b', set: { role: 'body', color: '#ffffff' }, remove: ['background'] }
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
		expect(withTracks(bare).tracks.map((t) => t.id)).toEqual(['title', 'body']);
	});

	it('knows what it can edit', () => {
		expect(editable(doc())).toBe(true);
		expect(editable({ ...doc(), kind: 'timed' })).toBe(false);
		const media = doc();
		media.tracks[0].items[0].content = { type: 'media', asset: 'f1' } as never;
		expect(editable(media)).toBe(false);
		// A second item on one page of one track: this screen would lose it.
		const doubled = doc();
		doubled.tracks[1].items.push(text('b-again', 0, 'دوباره'));
		expect(editable(doubled)).toBe(false);
	});

	it('offers the two brand colours of the site, and nothing that is not a colour', () => {
		expect(brandColours({ primary: '#0F766E', accent: '#f59e0b' }, ['a', 'b'])).toEqual([
			{ label: 'a', hex: '#0F766E' },
			{ label: 'b', hex: '#f59e0b' }
		]);
		expect(brandColours({ primary: 'red', accent: '#f59e0b' }, ['a', 'b'])).toEqual([{ label: 'b', hex: '#f59e0b' }]);
		expect(brandColours(null, ['a', 'b'])).toEqual([]);
	});

	it('picks readable text for a background', () => {
		expect(inkOn('#0f766e')).toBe('#ffffff');
		expect(inkOn('#fde68a')).toBe('#111827');
	});

	it('a carousel has at most 20 pages', () => {
		expect(MAX_PAGES).toBe(20);
	});

	it('a preview address names the page and stays the same across saves', () => {
		expect(previewPath('abc', 2)).toBe('/v1/studio/compositions/abc/pages/2/preview');
	});

	it('only the edited page has a new stamp, so only it is drawn again', () => {
		const before = pagesOf(doc());
		const after = before.map((p, n) => (n === 1 ? { ...p, body: 'تازه' } : p));
		expect(after.map((p, n) => stampOf(p, 0) !== stampOf(before[n], 0))).toEqual([false, true]);
		// A reload of the screen asks for every picture again.
		expect(stampOf(before[0], 1)).not.toBe(stampOf(before[0], 0));
	});
});

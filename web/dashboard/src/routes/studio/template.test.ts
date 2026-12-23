import { describe, expect, it } from 'vitest';
import { type Composition, editable, newPage, opsFor, pagesOf, withIds, withTracks } from './logic';
import { hasNumber, refusedSlot } from './template';

const item = (id: string, page: number, layout: string, slots: Record<string, string>, props: Record<string, unknown> = {}) => ({
	id,
	at: { page },
	content: { type: 'template' as const, template: `tip@1/${layout}`, slots },
	props
});
const doc = (): Composition => ({
	format: 1,
	kind: 'paged',
	canvas: { width: 1080, height: 1350 },
	tracks: [
		{
			id: 'title',
			kind: 'visual',
			items: [item('p0', 0, 'cover', { title: 'پرسش' }, { ground: 'primary', drawing: 'tooth' }), item('p1', 1, 'body', { title: 'یک' }), item('p2', 2, 'closing', { title: 'پایان' })]
		}
	]
});

describe('a template carousel', () => {
	it('is read as pages of slots, and no change means no ops', () => {
		expect(editable(doc())).toBe(true);
		const pages = pagesOf(doc());
		expect(pages.map((p) => [p.tpl?.layout, p.tpl?.ground, p.tpl?.slots.title])).toEqual([
			['cover', 'primary', 'پرسش'],
			['body', 'page', 'یک'],
			['closing', 'page', 'پایان']
		]);
		expect(opsFor(doc(), pages, pages)).toEqual([]);
		expect(withTracks(doc()).tracks).toHaveLength(1);
	});

	it('sends words as slots and choices as the props the layout reads', () => {
		const before = pagesOf(doc());
		const after = before.map((p, n) => (n === 1 ? { ...p, tpl: { ...p.tpl!, slots: { title: 'دو' }, number: false } } : p));
		expect(opsFor(doc(), before, after)).toEqual([
			{ op: 'set_content', id: 'p1', content: { type: 'template', template: 'tip@1/body', slots: { title: 'دو' } } },
			{ op: 'set_props', id: 'p1', set: { ground: 'page', page_number: false } }
		]);
	});

	it('a new page is one body item, and a removed page one removal', () => {
		const before = pagesOf(doc());
		const added = [before[0], before[1], newPage(before, 'k'), before[2]];
		const ops = opsFor(doc(), before, added);
		expect(ops.map((o) => o.op)).toEqual(['add_item', 'place_item']);
		expect(withIds(doc(), added)[2].bodyId).toBeUndefined();
		expect(opsFor(doc(), before, before.slice(0, 2))).toEqual([{ op: 'remove_item', id: 'p2' }]);
	});

	it('asks for a source only where the words hold a digit', () => {
		const page = pagesOf(doc())[1].tpl!;
		expect(hasNumber(page)).toBe(false);
		for (const words of ['۳ گام', '3 گام', '٣ گام']) expect(hasNumber({ ...page, slots: { title: words } })).toBe(true);
		expect(hasNumber({ ...page, slots: { source: '۱۴۰۴' } })).toBe(false);
	});

	it("finds the refused slot in the server's field codes", () => {
		expect(refusedSlot({ '/ops/pages[2].slots.title': 'studio.slot.overflow' })).toEqual({ page: 2, slot: 'title', code: 'studio.slot.overflow' });
		expect(refusedSlot({ '/ops': 'studio.page.overlap' })).toBeNull();
	});
});

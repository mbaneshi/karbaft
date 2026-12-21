import { describe, expect, it } from 'vitest';
import { docToNode, fieldsOf, instanceOf, nodeToDoc, pieceDefs, pieceVersion, templates, toPiece, twinDefs, type PieceRow } from './pieces';
import { withSectionIds, type Doc } from '$lib/pageOps';
import type { BlockDef } from '$lib/types';

// The kernel's shared case file: nodeToDoc must invert the kernel's tree for each.
const files = import.meta.glob<string>('../../../../../crates/core/tests/fixtures/page_ops.json', {
	query: '?raw',
	import: 'default',
	eager: true
});
const fixture = JSON.parse(Object.values(files)[0]) as { cases: { name: string; before: Doc }[] };

const piece = (type: string, version: number, over: Record<string, unknown> = {}) => ({
	type,
	version,
	label: `قطعه ${version}`,
	hint: 'یک کادر',
	description: '',
	region: 'page',
	schema: { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان' } } },
	variants: [{ id: 'card', label: 'کارت', body: { id: 'box', type: 'box', props: {} } }],
	slots: [{ name: 'media', label: 'تصویر', accepts: ['image'], max: 1 }],
	fixtures: [{ title: 'نمونه' }],
	...over
});
const row = (data: Record<string, unknown>, n = 1): PieceRow => ({ id: `r${n}`, version: 1, data });

const defs: BlockDef[] = [
	{ type: 'box', label: 'کادر', accepts: 'page', schema: { type: 'object', properties: {} } },
	{ type: 'heading', label: 'تیتر', schema: { type: 'object', properties: { text: { type: 'string', 'x-label': 'متن تیتر', maxLength: 300 }, level: { type: 'integer' } } } },
	{
		type: 'image',
		label: 'تصویر',
		schema: { type: 'object', properties: { image_src: { type: 'string', 'x-label': 'تصویر', 'x-widget': 'image' }, image_alt: { type: 'string', 'x-label': 'متن جایگزین' } } }
	}
];

describe('pieces', () => {
	it('pieceDefs keeps the latest version of each type and leaves templates out of the picker', () => {
		const rows = [
			row(piece('lib_a', 1), 1),
			row(piece('lib_a', 2), 2),
			row(piece('lib_b', 1), 3),
			row(piece('lib_t', 1, { region: 'page_template' }), 4)
		];
		const out = pieceDefs(rows);
		expect(out.map((d) => [d.type, d.version])).toEqual([
			['lib_a', 2],
			['lib_b', 1]
		]);
		expect(out[0].label).toBe('قطعه 2');
		expect(out[0].slots?.[0].name).toBe('media');
		expect(out[0].variants?.map((v) => v.id)).toEqual(['card']);
		expect(pieceVersion(rows, 'lib_a', 1)?.label).toBe('قطعه 1');
		expect(templates(rows).map((t) => t.type)).toEqual(['lib_t']);
	});

	it('instanceOf places the latest version with the first fixture and an empty slot per name', () => {
		const [d] = pieceDefs([row(piece('lib_a', 3))]);
		const b = instanceOf(d, () => 'b-1');
		expect(b).toEqual({
			id: 'b-1',
			type: 'lib_a',
			version: 3,
			props: { title: 'نمونه' },
			children: [{ id: 'b-1-media', type: 'slot', props: { name: 'media' }, children: [] }]
		});
	});

	it('toPiece makes ticked fields props and the rest literal', () => {
		const selection = {
			id: 'box',
			type: 'box',
			props: {},
			children: [
				{ id: 'h', type: 'heading', props: { text: 'تیتر من', level: 2 } },
				{ id: 'i', type: 'image', props: { image_src: '/a.png', image_alt: 'الف' } }
			]
		};
		const fields = fieldsOf(selection, defs);
		expect(fields.map((f) => [f.id, f.key])).toEqual([
			['h', 'text'],
			['i', 'image_src']
		]);
		const p = toPiece(selection, [{ id: 'h', key: 'text', name: 'title' }], defs, { type: 'lib_mine', label: 'قطعهٔ من', hint: 'یک کادر' });
		expect(p.type).toBe('lib_mine');
		expect(p.region).toBe('page');
		expect(p.schema.properties).toEqual({ title: { type: 'string', 'x-label': 'متن تیتر', maxLength: 300 } });
		expect(p.fixtures).toEqual([{ title: 'تیتر من' }]);
		const body = p.variants[0].body as typeof selection;
		expect(body.children[0].props.text).toBe('{{props.title}}');
		expect(body.children[1].props).toEqual({ image_src: '/a.png', image_alt: 'الف' });
		expect(selection.children[0].props.text).toBe('تیتر من');
		// An image prop brings its alt text with it.
		const q = toPiece(selection, [{ id: 'i', key: 'image_src', name: 'photo_src' }], defs, { type: 'lib_m2', label: 'م', hint: '' });
		expect(Object.keys(q.schema.properties)).toEqual(['photo_src', 'photo_alt']);
		expect((q.variants[0].body as typeof selection).children[1].props).toEqual({ image_src: '{{props.photo_src}}', image_alt: '{{props.photo_alt}}' });
		expect(q.fixtures).toEqual([{ photo_src: '/a.png', photo_alt: 'الف' }]);
	});

	it("twinDefs takes the block's schema and variants", () => {
		const hero: BlockDef = {
			type: 'hero',
			label: 'بنر',
			group: 'intro',
			schema: { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان' } } },
			variants: [
				{ id: 'centered', label: 'وسط‌چین', description: '' },
				{ id: 'split', label: 'با تصویر', description: '' }
			],
			fixtures: [{ title: 'نمونه' }]
		};
		const out = twinDefs([{ type: 'hero', version: 2, label: 'بنر', variants: ['centered', 'split'] }, { type: 'gone', version: 2, label: 'x', variants: [] }], [hero]);
		expect(out).toHaveLength(1);
		expect(out[0]).toMatchObject({ type: 'hero', version: 2, label: 'بنر', group: 'intro', schema: hero.schema, slots: [] });
		expect(out[0].variants?.map((v) => v.id)).toEqual(['centered', 'split']);
		// Placed like the template: no sample props, no slots.
		expect(instanceOf(out[0], () => 'b-1')).toEqual({ id: 'b-1', type: 'hero', version: 2, props: {} });
	});

	it('nodeToDoc is the inverse of the tree for every shared case', () => {
		for (const c of fixture.cases) {
			const doc = withSectionIds(c.before);
			expect(nodeToDoc(docToNode(doc)), c.name).toEqual(doc);
		}
	});
});

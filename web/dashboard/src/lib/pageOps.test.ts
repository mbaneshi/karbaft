import { describe, expect, it } from 'vitest';
import { KINDS, diffDoc, pageBlocks, withSectionIds, type Doc } from './pageOps';

// The case file the kernel's apply is tested against
// (crates/core/tests/page_change.rs): one contract, two sides.
const files = import.meta.glob<string>('../../../../crates/core/tests/fixtures/page_ops.json', {
	query: '?raw',
	import: 'default',
	eager: true
});
const fixture = JSON.parse(Object.values(files)[0]) as {
	kinds: string[];
	ids: { name: string; doc: Doc; ids: string[] }[];
	cases: { name: string; before: Doc; after: Doc; ops: unknown[] }[];
};

describe('pageOps', () => {
	it('reads the shared case file', () => {
		expect(fixture.cases.length).toBeGreaterThanOrEqual(19);
	});

	it('emits exactly the operations of every shared case', () => {
		for (const c of fixture.cases) {
			expect(diffDoc(withSectionIds(c.before), withSectionIds(c.after)), c.name).toEqual(c.ops);
		}
	});

	it('derives the same section ids as the kernel', () => {
		for (const c of fixture.ids) {
			expect(
				withSectionIds(c.doc).sections.map((s) => s.id),
				c.name
			).toEqual(c.ids);
		}
	});

	it('the editor emits only the kinds the server offers', () => {
		expect(KINDS).toEqual(fixture.kinds);
	});

	it('no change, no operations', () => {
		for (const c of fixture.cases) {
			const d = withSectionIds(c.before);
			expect(diffDoc(d, d), c.name).toEqual([]);
		}
	});

	it('withSectionIds copies and keeps explicit ids', () => {
		const doc: Doc = { sections: [{ id: 'top', blocks: [] }, { blocks: [] }] };
		const out = withSectionIds(doc);
		expect(out.sections.map((s) => s.id)).toEqual(['top', 'section-2']);
		expect(doc.sections[1].id).toBeUndefined();
	});

	it('pageBlocks lists every block by id', () => {
		const m = pageBlocks(fixture.cases[0].before);
		expect([...m.keys()]).toEqual(['hero']);
		expect(pageBlocks(undefined).size).toBe(0);
	});
});

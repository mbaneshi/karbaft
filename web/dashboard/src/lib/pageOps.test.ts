import { describe, expect, it } from 'vitest';
import { Problem } from '$lib/api';
import { KINDS, asFormProblem, diffDoc, pageBlocks, pageChange, withSectionIds, type Doc } from './pageOps';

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
	cases: { name: string; from?: 'editor'; before: Doc; after: Doc; ops: unknown[] }[];
};

describe('pageOps', () => {
	it('reads the shared case file', () => {
		expect(fixture.cases.length).toBeGreaterThanOrEqual(19);
	});

	it('emits exactly the operations of every shared case', () => {
		// A case "from" the editor holds an operation the editor sends itself (unwrap).
		for (const c of fixture.cases.filter((c) => c.from !== 'editor')) {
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

	it('pageChange sends the operations and only the changed page fields', () => {
		const doc: Doc = { sections: [{ blocks: [{ id: 't1', type: 'text', props: { markdown: 'a' } }] }] };
		const saved = { slug: 'a', title: 'الف', published: true, doc: withSectionIds(doc) };
		const edited = { ...saved, title: 'ب', doc: { sections: [{ ...saved.doc.sections[0], band: 'brand' }] } };
		expect(pageChange(saved, edited)).toEqual({
			ops: [{ op: 'style', id: 'section-1', style: { surface: 'brand' } }],
			page: { title: 'ب' }
		});
		expect(pageChange(saved, saved)).toEqual({ ops: [] });
	});

	it('asFormProblem puts page pointers under /data and keeps /ops ones', () => {
		const p = new Problem({
			status: 422,
			title: 'v',
			detail: 'v',
			code: 'validation.failed',
			errors: { '/doc/sections/0/blocks/0/props/title': 'x', '/ops/0/id': 'y' },
			error_codes: { '/doc/sections/0/blocks/0/props/title': 'minLength', '/ops/0/id': 'node.not_found' }
		});
		const out = asFormProblem(p) as Problem;
		expect(out).toBeInstanceOf(Problem);
		expect(out.error_codes).toEqual({ '/data/doc/sections/0/blocks/0/props/title': 'minLength', '/ops/0/id': 'node.not_found' });
		expect(out.errors).toEqual({ '/data/doc/sections/0/blocks/0/props/title': 'x', '/ops/0/id': 'y' });
		expect(out.code).toBe('validation.failed');
	});
});

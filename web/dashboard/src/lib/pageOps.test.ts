import { describe, expect, it } from 'vitest';
import { Problem } from '$lib/api';
import { reactive } from '$lib/testing/reactive.svelte';
import { KINDS, PageJournal, asFormProblem, diffDoc, journalled, pageBlocks, pageChange, pinDoc, replay, unwrapDoc, withSectionIds, wrapDoc, type Doc, type PageOp } from './pageOps';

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
	cases: { name: string; from?: 'editor' | 'server'; before: Doc; after: Doc; ops: unknown[] }[];
};

describe('pageOps', () => {
	it('reads the shared case file', () => {
		expect(fixture.cases.length).toBeGreaterThanOrEqual(19);
	});

	it('emits exactly the operations of every shared case', () => {
		// A case "from" the editor holds an operation the editor sends itself (wrap, unwrap).
		for (const c of fixture.cases.filter((c) => c.from === undefined)) {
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

	it('wrapDoc and unwrapDoc give the after of the editor cases', () => {
		const editor = fixture.cases.filter((c) => c.from === 'editor');
		expect(editor.map((c) => c.name)).toEqual(expect.arrayContaining(['wrap two blocks in a stack', 'unwrap a stack']));
		for (const c of editor) {
			const doc = (c.ops as PageOp[]).reduce(
				(d, op) => (op.op === 'wrap' ? wrapDoc(d, op.ids, op.node) : op.op === 'unwrap' ? unwrapDoc(d, op.id) : op.op === 'pin' ? pinDoc(d, op.id, op.version, (t) => t === 'hero') : d),
				withSectionIds(c.before)
			);
			expect(diffDoc(doc, withSectionIds(c.after)), c.name).toEqual([]);
		}
	});

	it('pageBlocks reaches nested blocks', () => {
		const c = fixture.cases.find((c) => c.name === 'nest a grid in a stack')!;
		expect([...pageBlocks(c.after).keys()]).toEqual(['s1', 'h1', 'g2', 'x1']);
	});

	it('pageChange sends the journal first, then the diff of the rest', () => {
		const doc: Doc = {
			sections: [
				{
					blocks: [
						{ id: 't1', type: 'text', props: { markdown: 'a' } },
						{ id: 't2', type: 'text', props: { markdown: 'b' } }
					]
				}
			]
		};
		const saved = { slug: 'a', title: 'الف', published: true, doc: withSectionIds(doc) };
		const wrap: PageOp = { op: 'wrap', ids: ['t1', 't2'], node: { id: 's1', type: 'stack', props: {} } };
		expect(journalled(saved, wrap)).toBe(true);
		const wrapped = wrapDoc(saved.doc, wrap.ids, wrap.node);
		wrapped.sections[0].blocks[0].children![0].props = { markdown: 'تازه' };
		expect(pageChange(saved, { ...saved, doc: wrapped }, [wrap])).toEqual({
			ops: [wrap, { op: 'set', id: 't1', props: { markdown: 'تازه' } }]
		});
	});

	it('the journal records a wrap on a saved page held in $state', () => {
		// The page editor's saved page is reactive state: a proxy that structuredClone refuses.
		const saved = reactive(withSectionIds({ sections: [{ blocks: [{ id: 't1', type: 'text', props: { markdown: 'a' } }] }] }));
		const journal = new PageJournal();
		journal.reset(saved);
		const wrap: PageOp = { op: 'wrap', ids: ['t1'], node: { id: 's1', type: 'stack', props: {} } };
		journal.record(wrap);
		expect(journal.ops).toEqual([wrap]);
		expect(wrapDoc(saved, ['t1'], wrap.node).sections[0].blocks[0].id).toBe('s1');
	});

	it('a wrap of unsaved blocks is not journalled', () => {
		const saved = { doc: { sections: [{ blocks: [{ id: 't1', type: 'text', props: { markdown: 'a' } }] }] } };
		expect(journalled(saved, { op: 'wrap', ids: ['t1', 'new-1'], node: { id: 's1', type: 'stack', props: {} } })).toBe(false);
		expect(journalled(saved, { op: 'unwrap', id: 's9' })).toBe(false);
	});

	it('a pin to 1 of a templated type removes the version (stage 5d)', () => {
		const back = fixture.cases.find((c) => c.name === 'pin a hero back to its template')!;
		const doc = withSectionIds(back.before);
		const out = replay(doc, back.ops as PageOp[], (t) => t === 'hero');
		expect(out).toEqual(withSectionIds(back.after));
		expect('version' in out.sections[0].blocks[0]).toBe(false);
		// A library piece pinned to 1 keeps its version.
		expect(pinDoc(withSectionIds({ sections: [{ blocks: [{ id: 'p', type: 'lib_x', version: 2, props: {} }] }] }), 'p', 1).sections[0].blocks[0].version).toBe(1);
		// The journal keeps a convert of a saved template block.
		const journal = new PageJournal(doc);
		journal.record({ op: 'pin', id: 'h1', version: 1 });
		expect(journal.ops).toHaveLength(1);
	});

	it('the journal replays a pin', () => {
		// A pin is not seen by the diff (a version is not a prop): the editor journals it (stage 5c-2).
		const doc = withSectionIds({ sections: [{ blocks: [{ id: 'pr1', type: 'lib_x', version: 1, props: { title: 'a' } }] }] });
		const journal = new PageJournal(doc);
		const pin: PageOp = { op: 'pin', id: 'pr1', version: 2 };
		journal.record(pin);
		journal.record({ op: 'pin', id: 'nowhere', version: 2 });
		expect(journal.ops).toEqual([pin]);
		expect(replay(doc, journal.ops).sections[0].blocks[0].version).toBe(2);
		const saved = { slug: 'a', title: 'a', published: true, doc };
		const edited = { ...saved, doc: pinDoc(doc, 'pr1', 2) };
		expect(pageChange(saved, edited, journal.ops)).toEqual({ ops: [pin] });
	});

	it('asFormProblem leaves a pointer the save already wrote under /data', () => {
		const at = '/data/doc/sections/0/blocks/1/style/scrim';
		const p = new Problem({ status: 422, title: 'v', detail: 'v', code: 'validation.failed', error_codes: { [at]: 'contrast.use.strong' } });
		expect((asFormProblem(p) as Problem).error_codes).toEqual({ [at]: 'contrast.use.strong' });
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

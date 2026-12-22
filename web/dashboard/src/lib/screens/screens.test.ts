import { afterEach, describe, expect, it, vi } from 'vitest';
import type { ReadInfo, ViewDefinition, ViewNode } from '$lib/api/views';
import { BAZDID } from '$lib/messages/bazdid';
import { BAZDID as EN_BAZDID } from '$lib/messages/en/bazdid';
import { VIEWS } from '$lib/view/registry';
import served from '../../../e2e/fixtures/views.json';
import bazdidFa from './bazdid-overview.json';
import daftar from './daftar-table.json';
import bazdidEn from './en/bazdid-overview.json';
import { fill, SCREENS, TREE_KEY, TREE_SCREENS, useTree, type ScreenDocument, type ScreenName } from './index';

const DEFS = served.views as unknown as ViewDefinition[];
const READS = served.reads as unknown as ReadInfo[];

/** Every document file, the twin included, by file name. */
const FILES: Record<string, ScreenDocument> = {
	'bazdid-overview.json': bazdidFa as unknown as ScreenDocument,
	'en/bazdid-overview.json': bazdidEn as unknown as ScreenDocument,
	'daftar-table.json': daftar as unknown as ScreenDocument
};

const NAMES = Object.keys(SCREENS) as ScreenName[];

/** Every node below the root, parents first. */
function below(root: ViewNode): ViewNode[] {
	const out: ViewNode[] = [];
	const walk = (n: ViewNode) => {
		for (const c of n.children ?? []) {
			out.push(c);
			walk(c);
		}
	};
	walk(root);
	return out;
}

const node = (root: ViewNode, id: string) => below(root).find((n) => n.id === id)!;

/** The field a whole-string path names, or null for any other value. */
function pathField(v: unknown): string | null {
	if (typeof v !== 'string' || !v.startsWith('{{item.') || !v.endsWith('}}')) return null;
	return v.slice('{{item.'.length, -2);
}

afterEach(() => localStorage.removeItem(TREE_KEY));

describe('screen documents', () => {
	it('each screen document names only registered views', () => {
		for (const [file, doc] of Object.entries(FILES)) {
			const nodes = below(doc.root);
			expect(nodes.length, file).toBeGreaterThan(0);
			expect(new Set(nodes.map((n) => n.id)).size, `${file}: ids are unique`).toBe(nodes.length);
			for (const n of nodes) {
				const at = `${file} ${n.id}`;
				expect(VIEWS[n.type], `${at}: a renderer for ${n.type}`).toBeTruthy();
				expect(DEFS.some((d) => d.type === n.type), `${at}: a Definition of ${n.type}`).toBe(true);
				const read = n.bind ? READS.find((r) => r.name === n.bind!.from) : undefined;
				if (n.bind) expect(read, `${at}: the read ${n.bind.from}`).toBeTruthy();
				for (const [prop, v] of Object.entries(n.props ?? {})) {
					const field = pathField(v);
					if (field === null) continue;
					expect(read?.fields, `${at}: ${prop} is a path and the node reads nothing`).toBeTruthy();
					expect(read!.fields, `${at}: ${prop} names ${field}`).toContain(field);
				}
			}
		}
	});

	it('the switch is off for every screen on merge', () => {
		expect(Object.keys(TREE_SCREENS).sort()).toEqual([...NAMES].sort());
		expect(NAMES.length).toBe(2);
		for (const name of NAMES) {
			expect(TREE_SCREENS[name], name).toBe(false);
			expect(useTree(name), name).toBe(false);
		}
	});

	it('the local switch turns every screen on', () => {
		for (const other of ['0', 'true', 'on', '']) {
			localStorage.setItem(TREE_KEY, other);
			for (const name of NAMES) expect(useTree(name), `${name} with ${JSON.stringify(other)}`).toBe(false);
		}
		localStorage.setItem(TREE_KEY, '1');
		for (const name of NAMES) expect(useTree(name), name).toBe(true);
	});

	it('fill sets only what the document declares', () => {
		const d = FILES['daftar-table.json'];
		const before = structuredClone(d);
		const a = fill(d, { table: 'note', open: 'n1' });
		expect(node(a, 'rows').bind).toEqual({ from: 'daftar.browse', where: { table: 'note' } });
		expect(node(a, 'rows').props).toEqual({ idPrefix: 'daftar-', openKey: 'n1' });

		const closed = fill(d, { table: 'note', open: undefined });
		expect(node(closed, 'rows').props).toEqual({ idPrefix: 'daftar-' });
		expect(node(closed, 'rows').bind).toEqual({ from: 'daftar.browse', where: { table: 'note' } });
		expect(node(fill(d), 'rows')).toEqual(node(d.root, 'rows'));

		const b = FILES['bazdid-overview.json'];
		const kept = structuredClone(b);
		const filled = fill(b, { range: 'x' });
		expect(node(filled, 'trend').props?.caption).toBe('x');
		// nothing else differs from the document
		node(filled, 'trend').props = node(b.root, 'trend').props;
		expect(filled).toEqual(b.root);

		expect(() => fill(d, { tabel: 'note' })).toThrow(/tabel/);
		expect(() => fill(b, { table: 'note' })).toThrow(/table/);
		expect(() => fill(d, { constructor: 'x' })).toThrow(/constructor/);

		// the documents passed in are unchanged, and two calls give two trees
		expect(d).toEqual(before);
		expect(b).toEqual(kept);
		const one = fill(d, { table: 'note' });
		const two = fill(d, { table: 'note' });
		expect(one).toEqual(two);
		expect(one).not.toBe(two);
		expect(node(one, 'rows')).not.toBe(node(two, 'rows'));
		expect(one).not.toBe(d.root);
	});

	it("the words of the Bazdid overview are today's messages, in both languages", () => {
		type Words = typeof EN_BAZDID;
		const WORDS: [id: string, prop: string, word: (m: Words) => string][] = [
			['totals', 'label', (m) => m.section.overview],
			['visitors', 'label', (m) => m.visitorsTitle],
			['views', 'label', (m) => m.views],
			['avg-time', 'label', (m) => m.avgTime],
			['bounce', 'label', (m) => m.bounce],
			['trend', 'title', (m) => m.trend],
			['trend', 'emptyTitle', (m) => m.emptyTitle],
			['trend', 'emptyText', (m) => m.emptyWhy]
		];
		expect(WORDS).toHaveLength(8);
		// vitest runs in Persian, so BAZDID is the Persian copy
		expect(BAZDID.title).not.toBe(EN_BAZDID.title);
		for (const [file, messages] of [
			['bazdid-overview.json', BAZDID as Words],
			['en/bazdid-overview.json', EN_BAZDID]
		] as const) {
			for (const [id, prop, word] of WORDS) {
				expect(node(FILES[file].root, id).props?.[prop], `${file} ${id}.${prop}`).toBe(word(messages));
			}
		}
		// this page load is Persian, so the screen is the Persian document
		expect(SCREENS['bazdid-overview']).toEqual(FILES['bazdid-overview.json']);
		expect(SCREENS['daftar-table']).toEqual(FILES['daftar-table.json']);
	});

	it('an English page load takes the English twin', async () => {
		localStorage.setItem('karb.dashboard.lang', 'en');
		vi.resetModules();
		try {
			const english = await import('./index');
			expect(english.SCREENS['bazdid-overview']).toEqual(FILES['en/bazdid-overview.json']);
			// a document without words has no twin: it is the same file in both languages
			expect(english.SCREENS['daftar-table']).toEqual(FILES['daftar-table.json']);
			expect(Object.values(english.TREE_SCREENS)).toEqual([false, false]);
		} finally {
			localStorage.removeItem('karb.dashboard.lang');
			vi.resetModules();
		}
	});
});

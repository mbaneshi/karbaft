import { afterEach, describe, expect, it, vi } from 'vitest';
import type { ReadInfo, ViewDefinition, ViewNode } from '$lib/api/views';
import { buildMenu, routeMenus } from '$lib/menu';
import { BAZDID } from '$lib/messages/bazdid';
import { BAZDID as EN_BAZDID } from '$lib/messages/en/bazdid';
import { FLEET as EN_FLEET, REQUESTS as EN_REQUESTS } from '$lib/messages/en/fleet';
import { INBOX as EN_INBOX } from '$lib/messages/en/inbox';
import { USAGE as EN_USAGE } from '$lib/messages/en/usage';
import { FLEET, REQUESTS } from '$lib/messages/fleet';
import { BAZDID as PT_BAZDID } from '$lib/messages/pt/bazdid';
import { USAGE } from '$lib/messages/usage';
import { VIEWS } from '$lib/view/registry';
import served from '../../../e2e/fixtures/views.json';
import { INBOX } from '../../routes/inbox/messages';
import bazdidFa from './bazdid-overview.json';
import daftar from './daftar-table.json';
import bazdidEn from './en/bazdid-overview.json';
import homeEn from './en/operator-home.json';
import { fill, frameErrors, SCREENS, TREE_KEY, TREE_SCREENS, useTree, type ScreenDocument, type ScreenName, type SwitchedScreen } from './index';
import homeFa from './operator-home.json';
import bazdidPt from './pt/bazdid-overview.json';

const DEFS = served.views as unknown as ViewDefinition[];
const READS = served.reads as unknown as ReadInfo[];

/** Every document file, the twin included, by file name. */
const FILES: Record<string, ScreenDocument> = {
	'bazdid-overview.json': bazdidFa as unknown as ScreenDocument,
	'en/bazdid-overview.json': bazdidEn as unknown as ScreenDocument,
	'pt/bazdid-overview.json': bazdidPt as unknown as ScreenDocument,
	'daftar-table.json': daftar as unknown as ScreenDocument,
	'operator-home.json': homeFa as unknown as ScreenDocument,
	'en/operator-home.json': homeEn as unknown as ScreenDocument
};

const NAMES = Object.keys(SCREENS) as ScreenName[];
/** The screens that also have a route's own drawing, and so a switch. */
const SWITCHED = NAMES.filter((n) => n !== 'operator-home') as SwitchedScreen[];
/** The operator home's two files, by language. */
const HOME_FILES = ['operator-home.json', 'en/operator-home.json'] as const;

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
		expect(NAMES.length).toBe(3);
		expect(Object.keys(TREE_SCREENS).sort()).toEqual([...SWITCHED].sort());
		expect(SWITCHED.length).toBe(2);
		for (const name of SWITCHED) {
			expect(TREE_SCREENS[name], name).toBe(false);
			expect(useTree(name), name).toBe(false);
		}
	});

	it('the operator home has no switch', () => {
		// It has one drawing, its document: there is nothing to switch between.
		expect(Object.hasOwn(SCREENS, 'operator-home')).toBe(true);
		expect(Object.hasOwn(TREE_SCREENS, 'operator-home')).toBe(false);
		expect(SCREENS['operator-home'].screen).toBe('operator-home');
	});

	it('the local switch turns every screen on', () => {
		for (const other of ['0', 'true', 'on', '']) {
			localStorage.setItem(TREE_KEY, other);
			for (const name of SWITCHED) expect(useTree(name), `${name} with ${JSON.stringify(other)}`).toBe(false);
		}
		localStorage.setItem(TREE_KEY, '1');
		for (const name of SWITCHED) expect(useTree(name), name).toBe(true);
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

	it("the words of the Bazdid overview are today's messages, in every language", () => {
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
		expect(PT_BAZDID.title).not.toBe(EN_BAZDID.title);
		for (const [file, messages] of [
			['bazdid-overview.json', BAZDID as Words],
			['en/bazdid-overview.json', EN_BAZDID],
			['pt/bazdid-overview.json', PT_BAZDID]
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
			expect(english.SCREENS['operator-home']).toEqual(FILES['en/operator-home.json']);
			expect(Object.values(english.TREE_SCREENS)).toEqual([false, false]);
		} finally {
			localStorage.removeItem('karb.dashboard.lang');
			vi.resetModules();
		}
	});

	it('a Portuguese page load takes the Portuguese overview', async () => {
		localStorage.setItem('karb.dashboard.lang', 'pt');
		vi.resetModules();
		try {
			const portuguese = await import('./index');
			const root = portuguese.SCREENS['bazdid-overview'].root;
			expect(node(root, 'visitors').props?.label).toBe(PT_BAZDID.visitorsTitle);
			expect(portuguese.SCREENS['bazdid-overview']).toEqual(FILES['pt/bazdid-overview.json']);
			expect(portuguese.SCREENS['daftar-table']).toEqual(FILES['daftar-table.json']);
		} finally {
			localStorage.removeItem('karb.dashboard.lang');
			vi.resetModules();
		}
	});

	it("the Bazdid header and empty words are today's messages, and are accepted", () => {
		for (const [file, m] of [
			['bazdid-overview.json', BAZDID],
			['en/bazdid-overview.json', EN_BAZDID],
			['pt/bazdid-overview.json', PT_BAZDID]
		] as const) {
			const d = FILES[file];
			expect(d.header, file).toEqual({ title: m.title, description: m.description });
			expect(d.states, file).toEqual({ emptyWhenZero: ['views', 'visitors'], emptyTitle: m.emptyTitle, emptyText: m.emptyWhy });
			expect(frameErrors(d), file).toEqual([]);
		}
	});

	it('a wrong header or states is named in a sentence', () => {
		expect(frameErrors({ header: 'x' })).toEqual(['header must be an object.']);
		expect(frameErrors({ header: { description: '' } })).toEqual(['header.description must be a non-empty text.', 'header.title is missing.']);
		expect(frameErrors({ states: { emptyWhenZero: 'views', retry: true } })).toEqual([
			'states.emptyWhenZero must be a list of field names.',
			'states.retry is not a key of states.'
		]);
	});

	it('each read of the operator home is bound by one node', () => {
		for (const file of HOME_FILES) {
			const binds = below(FILES[file].root).filter((n) => n.bind);
			// one node a read, so one request a read for each drawing
			expect(binds.map((n) => n.bind!.from).sort(), file).toEqual(['fleet.requests', 'fleet.status', 'inbox.waiting', 'wallet.status']);
			expect(binds.map((n) => [n.id, n.type, n.bind!.from]), file).toEqual([
				['waiting-list', 'inbox-list', 'inbox.waiting'],
				['fleet-list', 'host-list', 'fleet.status'],
				['requests-list', 'request-list', 'fleet.requests'],
				['money-figures', 'wallet-figures', 'wallet.status']
			]);
			// a bind names its read and nothing else: no filter, no limit
			for (const n of binds) expect(Object.keys(n.bind!), `${file} ${n.id}`).toEqual(['from']);
		}
	});

	it('no fact of the operator home is written in the document', () => {
		for (const file of HOME_FILES) {
			expect(FILES[file].arguments, file).toEqual({});
			for (const n of below(FILES[file].root)) {
				const schema = DEFS.find((d) => d.type === n.type)!.schema;
				for (const [prop, v] of Object.entries(n.props ?? {})) {
					const fact = (schema.properties?.[prop] as Record<string, unknown> | undefined)?.['x-fact'] === true;
					if (fact) expect(pathField(v), `${file} ${n.id}.${prop} is a fact, so a path into its read`).not.toBeNull();
				}
			}
		}
	});

	it('each block links to a screen in the menu', () => {
		const menu = buildMenu(routeMenus, { controlRoom: true, perms: ['*:*'], groups: [], entities: [], currency: 'IRR' }).map((e) => e.href);
		for (const file of HOME_FILES) {
			const sections = below(FILES[file].root).filter((n) => n.type === 'view-section');
			// the issue's order: what waits first, then hosts and sites
			expect(sections.map((n) => n.id), file).toEqual(['waiting', 'fleet', 'requests', 'money']);
			expect(sections.map((n) => n.props?.href), file).toEqual(['/inbox', '/fleet', '/fleet/requests', '/usage']);
			for (const n of sections) {
				expect(menu, `${file} ${n.id}`).toContain(n.props?.href);
				expect(n.children, `${file} ${n.id} holds one block`).toHaveLength(1);
			}
			// four regions on one screen: each is named apart from the others
			expect(new Set(sections.map((n) => n.props?.title)).size, file).toBe(4);
		}
	});

	it("the words of the operator home are today's messages, in both languages", () => {
		type Messages = { INBOX: typeof EN_INBOX; FLEET: typeof EN_FLEET; REQUESTS: typeof EN_REQUESTS; USAGE: typeof EN_USAGE };
		const WORDS: [id: string, prop: string, word: (m: Messages) => string][] = [
			['waiting', 'more', (m) => m.INBOX.title],
			['fleet', 'more', (m) => m.FLEET.nav],
			['requests', 'more', (m) => m.REQUESTS.nav],
			['money', 'more', (m) => m.USAGE.nav],
			['waiting-list', 'emptyTitle', (m) => m.INBOX.empty],
			['waiting-list', 'emptyText', (m) => m.INBOX.emptyText],
			['fleet-list', 'emptyTitle', (m) => m.FLEET.empty],
			['fleet-list', 'emptyText', (m) => m.FLEET.emptyText]
		];
		expect(WORDS).toHaveLength(8);
		// vitest runs in Persian, so these are the Persian copies
		const fa = { INBOX, FLEET, REQUESTS, USAGE } as unknown as Messages;
		const en: Messages = { INBOX: EN_INBOX, FLEET: EN_FLEET, REQUESTS: EN_REQUESTS, USAGE: EN_USAGE };
		expect(fa.INBOX.title).not.toBe(en.INBOX.title);
		for (const [file, messages] of [
			['operator-home.json', fa],
			['en/operator-home.json', en]
		] as const) {
			for (const [id, prop, word] of WORDS) {
				expect(node(FILES[file].root, id).props?.[prop], `${file} ${id}.${prop}`).toBe(word(messages));
			}
		}
		expect(SCREENS['operator-home']).toEqual(FILES['operator-home.json']);
	});

	it('the operator home is filled with nothing, and a fill is a copy', () => {
		const d = FILES['operator-home.json'];
		const before = structuredClone(d);
		const one = fill(d);
		expect(one).toEqual(d.root);
		expect(one).not.toBe(d.root);
		expect(fill(d)).not.toBe(one);
		expect(() => fill(d, { limit: 50 })).toThrow(/limit/);
		expect(d).toEqual(before);
	});
});

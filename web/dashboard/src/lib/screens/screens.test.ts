import { lessonById } from '$lib/lessons';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { ReadInfo, ViewDefinition, ViewNode } from '$lib/api/views';
import { buildMenu, routeMenus } from '$lib/menu';
import { address } from './addresses';
import { BAZDID } from '$lib/messages/bazdid';
import { BAZDID as EN_BAZDID } from '$lib/messages/en/bazdid';
import { FLEET as EN_FLEET, REQUESTS as EN_REQUESTS } from '$lib/messages/en/fleet';
import { INBOX as EN_INBOX } from '$lib/messages/en/inbox';
import { USAGE as EN_USAGE } from '$lib/messages/en/usage';
import { FLEET, REQUESTS } from '$lib/messages/fleet';
import { BAZDID as PT_BAZDID } from '$lib/messages/pt/bazdid';
import { USAGE } from '$lib/messages/usage';
import { HOME } from '$lib/messages/home';
import { HOME as EN_HOME } from '$lib/messages/en/home';
import { HOME as PT_HOME } from '$lib/messages/pt/home';
import { VIEWS } from '$lib/view/registry';
import served from '../../../e2e/fixtures/views.json';
import { INBOX } from '../../routes/inbox/messages';
import bazdidFa from './bazdid-overview.json';
import daftar from './daftar-table.json';
import { draws, fill, SCREENS, worded, TREE_KEY, TREE_SCREENS, useTree, type ScreenDocument, type ScreenName, type SwitchedScreen } from './index';
import { frameErrors } from './check';
import homeFa from './operator-home.json';

const DEFS = served.views as unknown as ViewDefinition[];
const READS = served.reads as unknown as ReadInfo[];

/** Every document file, the twin included, by file name. */
const FILES: Record<string, ScreenDocument> = {
	'bazdid-overview.json': bazdidFa as unknown as ScreenDocument,
	'daftar-table.json': daftar as unknown as ScreenDocument,
	'operator-home.json': homeFa as unknown as ScreenDocument
};

const NAMES = Object.keys(SCREENS) as ScreenName[];
/** The screens that also have a route's own drawing, and so a switch. */
const SWITCHED = NAMES.filter((n) => !['operator-home', 'bazdid-overview', 'bazdid-live', 'bazdid-sources', 'bazdid-pages', 'bazdid-clicks', 'bazdid-devices', 'bazdid-paths', 'bazdid-places', 'sales-numbers'].includes(n)) as SwitchedScreen[];

/** The screens that are on: the founder's yes of 1 January 2027, for pages the reviewer found the same off and on. */
const ON: string[] = ['shop-products', 'files', 'shop-category', 'shop-delivery-method', 'shop-product', 'shop-request', 'daftar-table', 'guide', 'outbox', 'translations', 'daftar', 'daftar-query', 'languages', 'usage', 'end-users', 'sales', 'colleagues', 'appointments-settings', 'wallet',
	// One switch, one line: the next one is added without touching another.
	'crm-notice',
	'fleet-sites',
	'fleet-requests',
	'plans',
	'shop-settings',
	'studio-list',
	'content-week',
];
/** The operator home's two files, by language. */
const HOME_FILES = ['operator-home.json'] as const;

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

/** The words the operator home's document names, in one language (the control room has no Portuguese). */
function homeWords(lang: 'fa' | 'en' | 'pt') {
	if (lang === 'fa') return { home: HOME, inbox: INBOX, fleet: FLEET, requests: REQUESTS, usage: USAGE };
	// Portuguese takes the inbox's and the usage page's English here, as `SCREENS` does
	return { home: lang === 'en' ? EN_HOME : PT_HOME, inbox: EN_INBOX, fleet: EN_FLEET, requests: EN_REQUESTS, usage: EN_USAGE };
}

/**
 * Words of the operator home that the Portuguese copy leaves in English on
 * purpose, as the screen showed them before its document was one for every
 * language. They are not forgotten: they wait for the founder's yes to texts.
 */
const ENGLISH_IN_PORTUGUESE = ['sections', 'noRequests', 'noRequestsText'] as const;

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

	it('every lesson a document names is one', () => {
		const named: string[] = [];
		const walk = (node: { props?: object; children?: unknown[] }) => {
			named.push(...((node.props as { lessons?: string[] } | undefined)?.lessons ?? []));
			for (const child of node.children ?? []) walk(child as typeof node);
		};
		for (const name of NAMES) walk(SCREENS[name].root as never);
		expect(named).toContain('payment');
		expect(named.filter((id) => !lessonById(id))).toEqual([]);
	});

	it('the switch is on for the listed screens and no other', () => {
		expect(NAMES.length).toBe(53);
		expect(Object.keys(TREE_SCREENS).sort()).toEqual([...SWITCHED].sort());
		expect(SWITCHED.length).toBe(43);
		for (const name of SWITCHED) {
			expect(TREE_SCREENS[name], name).toBe(ON.includes(name));
			expect(useTree(name), name).toBe(ON.includes(name));
		}
	});

	it('a screen with one drawing has no switch', () => {
		// The operator home and the visits overview and live pages have one drawing, their document.
		for (const name of ['operator-home', 'bazdid-overview', 'bazdid-live', 'bazdid-sources', 'bazdid-pages', 'bazdid-clicks', 'bazdid-devices', 'bazdid-paths', 'bazdid-places', 'sales-numbers'] as const) {
			expect(Object.hasOwn(TREE_SCREENS, name)).toBe(false);
			expect(SCREENS[name].screen).toBe(name);
		}
	});

	it('the local switch turns every screen on', () => {
		for (const other of ['0', 'true', 'on', '']) {
			localStorage.setItem(TREE_KEY, other);
			for (const name of SWITCHED) expect(useTree(name), `${name} with ${JSON.stringify(other)}`).toBe(ON.includes(name));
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

	it("the Bazdid overview is one document whose keys give today's messages, in every language", () => {
		const raw = FILES['bazdid-overview.json'];
		// vitest runs in Persian, so BAZDID is the Persian copy
		expect(PT_BAZDID.title).not.toBe(EN_BAZDID.title);
		for (const m of [BAZDID as typeof EN_BAZDID, EN_BAZDID, PT_BAZDID]) {
			const d = worded(raw, m);
			expect(frameErrors(d)).toEqual([]);
			expect(d.header).toEqual({ title: m.title, description: m.description });
			expect(d.states).toEqual({ nothingHere: { emptyTitle: m.emptyTitle, emptyText: m.emptyWhy } });
			const got = (id: string, prop: string) => node(d.root, id).props?.[prop];
			expect([got('totals', 'label'), got('visitors', 'label'), got('views', 'label'), got('avg-time', 'label'), got('bounce', 'label')]).toEqual([
				m.section.overview,
				m.visitorsTitle,
				m.views,
				m.avgTime,
				m.bounce
			]);
			expect([got('trend', 'title'), got('trend', 'emptyTitle'), got('trend', 'emptyText')]).toEqual([m.trend, m.emptyTitle, m.emptyWhy]);
		}
		expect(SCREENS['bazdid-overview']).toEqual(worded(raw, BAZDID));
		expect(SCREENS['daftar-table']).toEqual(FILES['daftar-table.json']);
	});

	it('an English page load takes the English twin', async () => {
		localStorage.setItem('karb.dashboard.lang', 'en');
		vi.resetModules();
		try {
			const english = await import('./index');
			expect(english.SCREENS['bazdid-overview']).toEqual(worded(FILES['bazdid-overview.json'], EN_BAZDID));
			// a document without words is the same in every language
			expect(english.SCREENS['daftar-table']).toEqual(FILES['daftar-table.json']);
			expect(english.SCREENS['operator-home']).toEqual(worded(FILES['operator-home.json'], homeWords('en')));
			expect(english.TREE_SCREENS).toEqual(TREE_SCREENS);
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
			expect(portuguese.SCREENS['bazdid-overview']).toEqual(worded(FILES['bazdid-overview.json'], PT_BAZDID));
			expect(portuguese.SCREENS['daftar-table']).toEqual(FILES['daftar-table.json']);
		} finally {
			localStorage.removeItem('karb.dashboard.lang');
			vi.resetModules();
		}
	});

	it('a wrong or unknown key of a new-form document is named in a sentence', () => {
		const good = worded(FILES['bazdid-overview.json'], BAZDID);
		expect(frameErrors({ ...good, shape: 2 })).toEqual(['shape must be 1.']);
		expect(frameErrors({ ...good, refresh: true })).toEqual(['refresh is not a key of the document.']);
		expect(frameErrors({ ...good, header: 'x' })).toEqual(['header must be an object.']);
		expect(frameErrors({ ...good, header: { description: '' } })).toEqual(['header.description must be a text key.', 'header.title is missing.']);
		expect(frameErrors({ ...good, states: { emptyWhenZero: ['views'] } })).toEqual(['emptyWhenZero is not a key of states.']);
		expect(frameErrors(worded({ ...good, header: { title: 'text:nothing' } }, BAZDID))).toEqual(['there are no words for text:nothing.']);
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

	it('every text key of every document has a word in Persian, English and Portuguese', () => {
		const words: Record<string, object[]> = {
			'bazdid-overview.json': [BAZDID, EN_BAZDID, PT_BAZDID],
			'daftar-table.json': [{}, {}, {}],
			'operator-home.json': [homeWords('fa'), homeWords('en'), homeWords('pt')]
		};
		expect(Object.keys(words).sort()).toEqual(Object.keys(FILES).sort());
		for (const [file, languages] of Object.entries(words))
			for (const [i, m] of languages.entries()) expect(frameErrors(worded(FILES[file], m)), `${file}, language ${i}`).toEqual([]);
		expect(SCREENS['operator-home']).toEqual(worded(FILES['operator-home.json'], homeWords('fa')));
	});

	it('in Portuguese the operator home reads as it did: in English, on purpose', () => {
		for (const key of ENGLISH_IN_PORTUGUESE) expect(PT_HOME[key], key).toEqual(EN_HOME[key]);
		const d = FILES['operator-home.json'];
		expect(worded(d, homeWords('pt'))).toEqual(worded(d, homeWords('en')));
	});

	it('a header takes no value from a record while no document declares a main read', () => {
		const d = FILES['bazdid-overview.json'];
		expect(frameErrors(worded({ ...d, header: { title: '{{item.title}}' } }, BAZDID))).toEqual(['header.title must be words: the document declares no main read.']);
	});

	it('a document holds no visible text of its own: a text key or one whole {{item.x}}', () => {
		const VISIBLE = ['label', 'title', 'description', 'caption', 'more', 'emptyTitle', 'emptyText'];
		const VALUE = /^(text:[A-Za-z0-9_.]+|\{\{item\.[a-z][a-z0-9_]*\}\})$/;
		const raw: string[] = [];
		const walk = (at: string, v: unknown) => {
			if (typeof v !== 'object' || v === null) return;
			for (const [k, x] of Object.entries(v)) {
				if (VISIBLE.includes(k) && typeof x === 'string' && !VALUE.test(x)) raw.push(`${at}.${k}: ${x}`);
				else walk(`${at}.${k}`, x);
			}
		};
		for (const [file, d] of Object.entries(FILES)) walk(file, { header: (d as { header?: unknown }).header, states: (d as { states?: unknown }).states, root: d.root });
		expect(raw).toEqual([]);
	});

	it("the words of the operator home are today's messages, in every language", () => {
		type Messages = { HOME: typeof EN_HOME; INBOX: typeof EN_INBOX; FLEET: typeof EN_FLEET; REQUESTS: typeof EN_REQUESTS; USAGE: typeof EN_USAGE };
		const WORDS: [id: string, prop: string, word: (m: Messages) => string][] = [
			['waiting', 'title', (m) => m.HOME.sections.waiting],
			['fleet', 'title', (m) => m.HOME.sections.fleet],
			['requests', 'title', (m) => m.HOME.sections.requests],
			['money', 'title', (m) => m.HOME.sections.money],
			['waiting', 'more', (m) => m.INBOX.title],
			['fleet', 'more', (m) => m.FLEET.nav],
			['requests', 'more', (m) => m.REQUESTS.nav],
			['money', 'more', (m) => m.USAGE.nav],
			['waiting-list', 'emptyTitle', (m) => m.INBOX.empty],
			['waiting-list', 'emptyText', (m) => m.INBOX.emptyText],
			['fleet-list', 'emptyTitle', (m) => m.FLEET.empty],
			['fleet-list', 'emptyText', (m) => m.FLEET.emptyText],
			['requests-list', 'emptyTitle', (m) => m.HOME.noRequests],
			['requests-list', 'emptyText', (m) => m.HOME.noRequestsText]
		];
		// vitest runs in Persian, so these are the Persian copies
		const fa = { HOME, INBOX, FLEET, REQUESTS, USAGE } as unknown as Messages;
		const en: Messages = { HOME: EN_HOME, INBOX: EN_INBOX, FLEET: EN_FLEET, REQUESTS: EN_REQUESTS, USAGE: EN_USAGE };
		expect(fa.INBOX.title).not.toBe(en.INBOX.title);
		// Portuguese shows the English here on purpose (ENGLISH_IN_PORTUGUESE)
		for (const [lang, messages] of [
			['fa', fa],
			['en', en],
			['pt', en]
		] as const) {
			const root = worded(FILES['operator-home.json'], homeWords(lang)).root;
			for (const [id, prop, word] of WORDS) expect(node(root, id).props?.[prop], `${lang} ${id}.${prop}`).toBe(word(messages));
		}
		expect(SCREENS['operator-home']).toEqual(worded(FILES['operator-home.json'], homeWords('fa')));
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

describe('every document draws', () => {
	// A document that names a word it was not given is drawn by nobody: the page falls back to its own drawing in silence.
	it.each(Object.keys(SCREENS) as ScreenName[])('%s', (name) => {
		expect(draws(SCREENS[name])).toBe(true);
	});
});

describe('screen names', () => {
	const pages = import.meta.glob('../../routes/**/+page.svelte');

	it('a document names only screens that have a page', () => {
		const named = [...JSON.stringify(Object.values(SCREENS)).matchAll(/"to":"([^"]*)"/g)].map((m) => m[1]);
		expect(named.length).toBeGreaterThan(0);
		for (const name of named) expect(pages[`../../routes${address(name)}/+page.svelte`], name).toBeDefined();
		expect(pages[`../../routes${address('bazdid-nothing')}/+page.svelte`]).toBeUndefined();
	});
});

describe('a document that follows its read', () => {
	const routes = import.meta.glob('../../routes/**/*.svelte', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;

	// The timer stands in the shared report host, which reads the document; a route with its own drawing holds none.
	it('is asked again by the host that reads `follow`, and no other route holds a timer for it (a text search, not a run)', () => {
		const host = routes['../../routes/bazdid/ReportScreen.svelte'];
		expect(host).toContain('.follow');
		expect(host).toContain('setInterval(');
		for (const [name, doc] of Object.entries(SCREENS)) {
			// A page names its document itself, or hands the name to the host.
			const drawn = Object.values(routes).filter((code) => code.includes(`SCREENS['${name}']`) || code.includes(`screen="${name}"`));
			expect(drawn.length, name).toBeGreaterThan(0);
			expect(drawn.some((code) => code.includes('setInterval(')), name).toBe(false);
			if (doc.follow) expect(drawn.some((code) => code.includes('<ReportScreen ')), name).toBe(true);
		}
	});
});

describe('money in a document', () => {
	const cards = (n: ViewNode): ViewNode[] => [...(n.props?.format ? [n] : []), ...(n.children ?? []).flatMap(cards)];
	const files = import.meta.glob('./*.json', { import: 'default', eager: true }) as Record<string, ScreenDocument>;
	/** Words for a unit of money, in the dashboard's three languages. */
	const UNIT = /تومان|ریال|یورو|toman|rial|euro|€/i;

	it("a label over the site's money names no unit: the site says it", async () => {
		for (const lang of ['fa', 'en', 'pt']) {
			vi.resetModules();
			localStorage.setItem('karb.dashboard.lang', lang);
			const { SCREENS: worded } = await import('./index');
			for (const [name, d] of Object.entries(worded)) for (const n of cards(d.root)) if (n.props?.format === 'money') expect(String(n.props.label ?? n.props.title), `${name} (${lang})`).not.toMatch(UNIT);
		}
		localStorage.removeItem('karb.dashboard.lang');
		vi.resetModules();
	});

	it("rial stands only in our wallet's screens, and the site's money never in them", () => {
		for (const [file, d] of Object.entries(files)) {
			const wallet = JSON.stringify(d).includes('"wallet.');
			for (const n of cards(d.root)) expect(n.props?.format, file).not.toBe(wallet ? 'money' : 'rial');
		}
	});
});

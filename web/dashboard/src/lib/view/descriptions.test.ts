/**
 * A description says what its component really takes (#670, interface count
 * part 9). Read from the source, not from a list kept by hand:
 *
 * - a view Definition (`GET /v1/views`, the copy in `e2e/fixtures/views.json`
 *   that `crates/server/tests/views.rs` keeps current) against the properties
 *   and defaults of the component `registry.ts` draws it with;
 * - a catalog entry's `props` list against its component.
 *
 * A property or a default on one side only is a red test that names it.
 * What a Definition cannot reach stays in `NOT_REACHED`, one reason each;
 * an entry there that is no longer true is red too.
 */
import { describe, expect, it } from 'vitest';
import { CATALOG } from '$lib/components/catalog';
import VIEWS_FILE from '../../../e2e/fixtures/views.json';
import { VIEWS } from './registry';

const SOURCES = import.meta.glob('/src/lib/**/*.svelte', { query: '?raw', eager: true, import: 'default' }) as Record<string, string>;
const CATALOG_FILES = import.meta.glob('/src/lib/**/*.catalog.ts', { query: '?raw', eager: true, import: 'default' }) as Record<string, string>;
const REGISTRY = (import.meta.glob('/src/lib/view/registry.ts', { query: '?raw', eager: true, import: 'default' }) as Record<string, string>)['/src/lib/view/registry.ts'];

/** The component file of each view type, read from the registry's own imports. */
function componentFiles(): Record<string, string> {
	const files: Record<string, string> = {};
	const imports: Record<string, string> = {};
	for (const m of REGISTRY.matchAll(/import\s+(\w+)\s+from\s+'([^']+)'/g)) imports[m[1]] = m[2];
	for (const m of REGISTRY.matchAll(/import\s*\{([^}]+)\}\s*from\s+'([^']+)'/g))
		for (const n of m[1].split(',')) imports[n.trim()] = `${m[2]}/${n.trim()}.svelte`;
	for (const m of REGISTRY.matchAll(/'([\w-]+)':\s*\{\s*component:\s*(\w+)/g)) {
		const from = imports[m[2]];
		files[m[1]] = from.startsWith('./') ? `/src/lib/view/${from.slice(2)}` : from.replace('$lib', '/src/lib');
	}
	// A view loaded when a document names it: `'type': { load: () => import('./X.svelte'), …`.
	for (const m of REGISTRY.matchAll(/'([\w-]+)':\s*\{\s*load:\s*\(\) => import\('([^']+\.svelte)'\)/g))
		files[m[1]] = m[2].startsWith('./') ? `/src/lib/view/${m[2].slice(2)}` : m[2].replace('$lib', '/src/lib');
	return files;
}

interface Taken {
	/** Every property the component takes; `...rest` is not one. */
	names: string[];
	/** The defaults written in the destructuring, as source text. */
	defaults: Record<string, string>;
	/** Properties whose type is a snippet: drawn content, not data. */
	snippets: string[];
}

/** Splits at the top level of brackets and quotes. */
function split(body: string, at: string): string[] {
	const out: string[] = [];
	let depth = 0;
	let quote = '';
	let cur = '';
	const text = body.replaceAll('=>', '=\u21d2');
	for (const ch of text) {
		if (quote) {
			cur += ch;
			if (ch === quote) quote = '';
			continue;
		}
		if ('\'"`'.includes(ch)) quote = ch;
		else if ('{([<'.includes(ch)) depth++;
		else if ('})]>'.includes(ch)) depth--;
		if (at.includes(ch) && depth === 0) {
			out.push(cur);
			cur = '';
		} else cur += ch;
	}
	out.push(cur);
	return out.map((p) => p.trim().replaceAll('=\u21d2', '=>')).filter(Boolean);
}

/** The index of the bracket that closes the one at `open`. */
function closing(text: string, open: number): number {
	let depth = 0;
	for (let i = open; i < text.length; i++) {
		if (text[i] === '{') depth++;
		else if (text[i] === '}' && --depth === 0) return i;
	}
	return -1;
}

/** What a component takes: its `let { ... }: { ... } = $props()`. */
export function taken(source: string): Taken | null {
	const src = source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:'"`])\/\/.*$/gm, '$1');
	const call = src.search(/=\s*\$props\(\)/);
	if (call < 0) return null;
	const start = src.lastIndexOf('let ', call);
	const decl = src.slice(start + 4, call).trim();
	if (!decl.startsWith('{')) return null;
	const end = closing(decl, 0);
	const names: string[] = [];
	const defaults: Record<string, string> = {};
	for (const part of split(decl.slice(1, end), ',')) {
		if (part.startsWith('...')) continue;
		const m = /^([A-Za-z_]\w*)(?:\s*:\s*\w+)?(?:\s*=\s*([\s\S]+))?$/.exec(part);
		if (!m) continue;
		names.push(m[1]);
		if (m[2] !== undefined) defaults[m[1]] = m[2].trim();
	}
	const snippets: string[] = [];
	const types = decl.slice(end + 1);
	const open = types.indexOf('{');
	if (open >= 0) {
		for (const part of split(types.slice(open + 1, closing(types, open)), ';\n')) {
			const m = /^([A-Za-z_]\w*)\??\s*:\s*([\s\S]+)$/.exec(part);
			if (!m) continue;
			if (!names.includes(m[1])) names.push(m[1]);
			if (/\bSnippet\b/.test(m[2])) snippets.push(m[1]);
		}
	}
	return { names, defaults, snippets };
}

/** A default written in the component, as the value a Definition would hold. */
function literal(text: string): { value: unknown } | null {
	if (/^'[^']*'$/.test(text)) return { value: text.slice(1, -1) };
	if (/^-?\d+(\.\d+)?$/.test(text)) return { value: Number(text) };
	if (text === 'true' || text === 'false') return { value: text === 'true' };
	if (text === 'null') return { value: null };
	return null;
}

interface Schema {
	properties?: Record<string, { default?: unknown }>;
}

/**
 * What differs between one view's Definition and its component. `filled` are
 * the properties the adapter gives from the read; `notReached` the ones no
 * Definition can set; `ownDefault` the defaults that are not a fixed value.
 */
export function differences(
	schema: Schema,
	source: string,
	filled: readonly string[],
	notReached: readonly string[],
	ownDefault: readonly string[],
	byTheTree: readonly string[] = []
): string[] {
	const t = taken(source);
	if (!t) return ['the component takes no properties'];
	const described = schema.properties ?? {};
	const out: string[] = [];
	for (const name of t.names) {
		if (t.snippets.includes(name)) continue;
		const known = name in described || filled.includes(name) || notReached.includes(name);
		if (!known) out.push(`${name}: the component takes it, nothing describes it`);
	}
	for (const name of Object.keys(described)) if (!t.names.includes(name) && !byTheTree.includes(name)) out.push(`${name}: described, the component does not take it`);
	for (const name of [...filled, ...notReached]) {
		if (!t.names.includes(name)) out.push(`${name}: listed, the component does not take it`);
		if (name in described) out.push(`${name}: listed as not described, and described`);
	}
	for (const [name, text] of Object.entries(t.defaults)) {
		if (!(name in described)) continue;
		const value = literal(text);
		const has = 'default' in described[name];
		if (ownDefault.includes(name)) {
			if (value) out.push(`${name}: listed as a default that is no fixed value, and it is one (${text})`);
			continue;
		}
		if (!value) out.push(`${name}: the component's default (${text}) is no fixed value and is not listed`);
		else if (!has) out.push(`${name}: the component's default ${text} is not in the Definition`);
		else if (JSON.stringify(described[name].default) !== JSON.stringify(value.value))
			out.push(`${name}: default ${JSON.stringify(described[name].default)} in the Definition, ${text} in the component`);
	}
	for (const [name, d] of Object.entries(described))
		if ('default' in d && t.names.includes(name) && !(name in t.defaults))
			out.push(`${name}: default ${JSON.stringify(d.default)} in the Definition, none in the component`);
	return out;
}

/** What the adapter of a view gives its component from the read (`adapters.ts`). */
const FILLED: Record<string, string[]> = {
	'list-detail': ['entity', 'load', 'loadRow', 'loadHistory', 'reveal', 'loadValue', 'run', 'link', 'filters', 'actions'],
	'entity-form': ['entity', 'run', 'id', 'version', 'value', 'title'],
	// `columns` is described too: a document names fields, and the adapter turns them into the component's columns.
	// `wraps`: the read says whether the page it stands in for breaks its lines; no document chooses.
	'data-table': ['load', 'reveal', 'wraps'],
	'view-head': ['pending', 'record'],
	'record-view': ['type', 'info', 'row', 'locked']
};

/**
 * Properties a component takes that no Definition can set, each with its
 * reason. Nothing is added here to make one reachable: that is a decision
 * about the views, not about this list.
 */
const NOT_REACHED: Record<string, Record<string, string>> = {
	'files-grid': {
		busy: 'the page head’s: the piece says while a file is going up'
	},
	'shop-products': {
		info: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		list: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		shut: 'the page head’s: the piece says when the shop is off or unread',
		held: 'the page head’s: the piece says while its cards have not arrived'
	},
	'shop-orders': {
		list: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		waiting: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		shut: 'the page head’s: the piece says when it was refused'
	},
	'language-switches': {
		read: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		save: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'usage-figures': {
		info: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		invocations: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		money: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		ledger: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'end-users-list': {
		who: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		list: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		erasure: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		info: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'sales-board': {
		read: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		entities: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		paymentsOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		offersOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		closedOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		mayOpen: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'colleague-list': {
		who: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		list: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		mayOpen: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'booking-switches': {
		read: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		readRow: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		keep: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		overview: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		run: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'client-notice': {
		run: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'site-fleet': {
		statusOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		requestsOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		entities: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		create: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		modulesOf: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'site-requests': {
		listOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		statusOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		attach: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		readEntity: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		saveEntity: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		ask: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		command: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'plans-board': {
		listOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		boughtOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		save: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		refundOf: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'studio-list': {
		modulesOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		entities: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		insert: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		closed: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'modules-list': {
		reload: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		land: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		list: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		send: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'crm-queue': {
		info: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		list: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		who: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		check: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		reconcile: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		gone: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		accept: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		mark: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		refuse: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		store: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'content-week': {
		weekOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		siteOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		lookAt: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		add: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		shiftTo: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		remove: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		send: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		mayOpen: 'the gallery’s: a preview opens none of the piece’s windows, so nothing is written from one',
		closed: 'told to the hand page, whose head button stands grey until there is a week'
	},
	'appointments-day': {
		read: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		dayOf: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		ahead: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		send: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		mayOpen: 'the gallery’s: a preview opens none of the piece’s windows, so nothing is written from one'
	},
	'crm-pipeline': {
		read: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		rows: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		update: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		mayOpen: 'the gallery’s: a preview opens none of the piece’s windows, so nothing is written from one'
	},
	'charges-setup': {
		list: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		send: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'crm-import': {
		info: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		businesses: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		create: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'daftar-query': {
		who: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		ask: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'daftar-tables': {
		list: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		who: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'translation-editor': {
		settings: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		entities: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		read: 'a function: the piece asks the server by itself; the gallery hands it a sample',
		send: 'a function: the piece asks the server by itself; the gallery hands it a sample'
	},
	'wallet-topup': {
		open: 'a function: the piece asks for the payment by itself; the gallery hands it one that opens nothing'
	},
	'access-key-form': {
		typesOf: 'a function: the piece reads by itself; the gallery hands it a sample',
		namesOf: 'a function: the piece reads by itself; the gallery hands it a sample',
		make: 'a function: the piece writes by itself; the gallery hands it one that writes nothing',
		makeForProgram: 'a function: the piece writes by itself; the gallery hands it one that writes nothing'
	},
	'closing-form': {
		list: 'a function: the piece reads by itself; the gallery hands it a sample',
		send: 'a function: the piece writes by itself; the gallery hands it one that writes nothing',
		dayOf: 'a function: the piece reads by itself; the gallery hands it a sample'
	},
	'guide-lessons': { load: 'a function: the piece reads by itself; the gallery hands it a sample' },
	'outbox-cards': {
		load: 'a function: the piece reads by itself; the gallery hands it a sample',
		send: 'a function: the piece writes by itself; the gallery hands it one that writes nothing'
	},
	'report-panel': {
		onretry: 'a function: a Definition holds data, and the view tree retries a failed read itself'
	},
	'view-map': {
		onretry: 'a function: a Definition holds data, and the view tree retries a failed read itself'
	},
	'list-detail': {
		q: 'the search text a person types, bound by a screen that keeps it in the address',
		visible: 'the columns a person chose to show, bound by a screen that remembers them'
	},
	'entity-form': {
		autofocus: 'where focus goes when a screen opens the form by itself; a view inside a page must not take focus',
		onsaved: 'a function: what the screen does after a save',
		ondeleted: 'a function: what the screen does after a delete',
		oncancel: 'a function: what the screen does when the person gives up',
		onreload: 'a function: offered after a version conflict, the screen reads the row again',
		onchange: 'a function: a live preview on the screen reads the draft',
		unsaved: 'the screen says the value is a restored revision, not what is saved',
		folded: 'which fields one screen tucks into a closed list; a choice of that screen, not of the record',
		foldedLabel: 'the words on that closed list, written by the same screen',
		prepare: 'a function: the screen fills what the person may leave empty'
	},
	'data-table': {
		visible: 'the columns a person chose to show, bound by a screen that remembers them',
		sort: 'the column a person sorted by, bound by the screen',
		desc: 'the direction of that sort, bound by the screen',
		filters: 'the filters a person set, bound by the screen',
		selected: 'the rows a person ticked, bound by the screen',
		reload: 'a counter the screen raises to read again after its own change',
		asked: 'the text of the screen’s own search field, so that a new one starts at page one',
		empty: 'drawn content for the empty table, given by the screen',
		link: 'a function: where a row\u2019s name leads, made by ViewTable from the view-action it holds',
		named: 'the column a row is called by, said by a read whose rows are no records',
		rowActionLabel: 'the header of the action column, which only a screen that draws row actions has',
		onrowopen: 'a function: what the screen does when a row is opened'
	}
};

/** What a Definition sets and the view tree draws itself, not the component, each with where. */
const BY_THE_TREE: Record<string, Record<string, string>> = {
	'data-table': {
		offText: 'ViewNode shows it in place of the table when the module is off',
		search: 'ViewTable draws the search field over the table',
		filter: 'ViewTable draws the choice box over the table'
	},
	'record-view': {
		offText: 'ViewNode shows it in place of the record when the module is off'
	}
};

/** Defaults that are not one fixed value, with the reason. */
const OWN_DEFAULT: Record<string, Record<string, string>> = {
	'report-panel': { emptyTitle: "the kit's sentence in the reader's language (KIT.emptyTitle)" }
};

const DEFINITIONS = (VIEWS_FILE as unknown as { views: { type: string; schema: Schema }[] }).views;

describe('a view Definition says what its component takes', () => {
	const files = componentFiles();

	it('every view type has a Definition, a renderer and a component file', () => {
		expect(Object.keys(files).sort()).toEqual(Object.keys(VIEWS).sort());
		expect(DEFINITIONS.map((d) => d.type).sort()).toEqual(Object.keys(VIEWS).sort());
		for (const file of Object.values(files)) expect(SOURCES[file], file).toBeTypeOf('string');
	});

	it.each(DEFINITIONS.map((d) => [d.type, d] as const))('%s: properties and defaults are the same on both sides', (type, d) => {
		const found = differences(
			d.schema,
			SOURCES[files[type]],
			FILLED[type] ?? [],
			Object.keys(NOT_REACHED[type] ?? {}),
			Object.keys(OWN_DEFAULT[type] ?? {}),
			Object.keys(BY_THE_TREE[type] ?? {})
		);
		expect(found, `${type} (${files[type]})`).toEqual([]);
	});

	it('every listed exception names a view that exists and says why', () => {
		for (const list of [FILLED, NOT_REACHED, OWN_DEFAULT, BY_THE_TREE]) for (const type of Object.keys(list)) expect(Object.keys(VIEWS)).toContain(type);
		for (const list of [NOT_REACHED, OWN_DEFAULT, BY_THE_TREE])
			for (const reasons of Object.values(list)) for (const reason of Object.values(reasons)) expect(reason.length).toBeGreaterThan(10);
	});

	// Planted faults: the check must go red for each.
	const statCard = () => {
		const d = DEFINITIONS.find((x) => x.type === 'stat-card')!;
		return { schema: d.schema, source: SOURCES[files['stat-card']] };
	};

	it('planted: a new property in the component is named', () => {
		const { schema, source } = statCard();
		const grown = source.replace(/\bcompare = true\b/, "compare = true,\n\t\ttone = 'calm'").replace(/compare\?: boolean;/, "compare?: boolean;\n\t\ttone?: 'calm' | 'loud';");
		expect(grown).not.toBe(source);
		expect(differences(schema, grown, [], [], [])).toEqual(['tone: the component takes it, nothing describes it']);
	});

	it('planted: a changed default in the component is named', () => {
		const { schema, source } = statCard();
		const changed = source.replace("format = 'number'", "format = 'percent'");
		expect(changed).not.toBe(source);
		expect(differences(schema, changed, [], [], [])).toEqual([`format: default "number" in the Definition, 'percent' in the component`]);
	});

	it('planted: a default dropped from the Definition is named', () => {
		const { schema, source } = statCard();
		const properties = structuredClone(schema.properties!);
		delete properties.better.default;
		expect(differences({ properties }, source, [], [], [])).toEqual(["better: the component's default 'up' is not in the Definition"]);
	});

	it('planted: a property described and gone from the component is named', () => {
		const { schema, source } = statCard();
		const properties = { ...schema.properties!, glow: {} };
		expect(differences({ properties }, source, [], [], [])).toEqual(['glow: described, the component does not take it']);
	});
});

/** The names a catalog entry's `props` list describes; `a / b` is two, `f()` a method. */
function describedNames(file: string): string[] | null {
	const at = /^\tprops:\s*\[/m.exec(file);
	if (!at) return null;
	let depth = 0;
	let end = at.index + at[0].length - 1;
	for (let i = end; i < file.length; i++) {
		if (file[i] === '[') depth++;
		else if (file[i] === ']' && --depth === 0) {
			end = i;
			break;
		}
	}
	const names: string[] = [];
	for (const m of file.slice(at.index, end).matchAll(/\{\s*name:\s*'([^']+)'/g))
		for (const n of m[1].split(' / ')) if (!n.includes('(')) names.push(n.trim());
	return names;
}

describe("a catalog entry's props list names what its component takes", () => {
	const entries = Object.entries(CATALOG_FILES)
		.map(([path, file]) => ({ path, file, names: describedNames(file), source: SOURCES[path.replace('.catalog.ts', '.svelte')] }))
		.filter((e) => e.names !== null && e.source !== undefined);

	it('reads the entries that carry a props list', () => {
		expect(CATALOG.length).toBeGreaterThan(0);
		expect(entries.length).toBeGreaterThan(30);
	});

	it.each(entries.map((e) => [e.path, e] as const))('%s', (_path, e) => {
		const t = taken(e.source);
		// A component without properties (it reads a store) describes none.
		if (!t) return;
		const slots = [...(/slots:\s*\[([^\]]*)\]/.exec(e.file)?.[1] ?? '').matchAll(/'(\w+)'/g)].map((m) => m[1]);
		const quiet = new Set(['class', 'children', ...t.snippets, ...slots]);
		const undescribed = t.names.filter((n) => !e.names!.includes(n) && !quiet.has(n));
		expect(undescribed, 'taken by the component, not in the props list').toEqual([]);
	});

	it('planted: a property the entry does not name is found', () => {
		const e = entries.find((x) => x.path.endsWith('/ScreenGuide.catalog.ts'))!;
		const names = e.names!.filter((n) => n !== 'shown');
		expect(taken(e.source)!.names.filter((n) => !names.includes(n))).toEqual(['shown']);
	});
});

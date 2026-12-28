/**
 * Screen documents (UI primitives stage 6b-2): the content of a dashboard
 * screen as a view tree (ADR 0047) with declared arguments, shipped with
 * the dashboard as `<screen>.json`. The route keeps the screen's frame (its
 * header, what it loads, its whole-screen waiting, failed and empty states)
 * and hands the tree what it loaded; `ViewTree` draws the content.
 *
 * A document is one for every language: where it holds words it names text
 * keys of its modules' words (`worded`). A server test
 * (`crates/server/tests/screens.rs`) checks every file with the kernel's
 * `check_view`, as written and with its arguments' examples filled in.
 *
 * A screen that also has a route's own drawing draws from its document
 * only when its switch is on. Every switch is off: to try the documents in
 * one browser, run
 * `localStorage.setItem('karb.screens.tree', '1'); location.reload()` in
 * the console, and `localStorage.removeItem('karb.screens.tree')` to go back.
 * A screen with one drawing, its document, has no switch: the operator home
 * (#804) is drawn from `operator-home.json` and by nothing else, and each of
 * its blocks reads for itself through `apiReads`.
 */
import type { ViewNode } from '$lib/api/views';
import { BAZDID } from '$lib/messages/bazdid';
import { FLEET, REQUESTS } from '$lib/messages/fleet';
import { HOME } from '$lib/messages/home';
import { INBOX } from '../../routes/inbox/messages';
import { USAGE } from '$lib/messages/usage';
import bazdidOverview from './bazdid-overview.json';
import daftarTable from './daftar-table.json';
import operatorHome from './operator-home.json';

export type ScreenName = 'bazdid-overview' | 'daftar-table' | 'operator-home';

/** The screens that also have a route's own drawing, and so a switch. */
export type SwitchedScreen = Exclude<ScreenName, 'operator-home'>;

/** One hole the route fills: a filter of the node's bind, or one of its props. */
export interface ScreenArgument {
	/** The id of the node the argument belongs to. */
	node: string;
	/** A filter of that node's `bind`. */
	where?: string;
	/** A prop of that node; never one that shows a fact. */
	prop?: string;
	/** A value the server test fills in to check the filled document. */
	example: unknown;
}

/** The page's own title and line under it (a trial: read only behind the switch). */
export interface ScreenHeader {
	title: string;
	description?: string;
}

/** The words of the two ways a screen can have nothing: a list's own two. */
export interface EmptyWords {
	emptyTitle?: string;
	emptyText?: string;
}

/**
 * The words for a screen whose one main read has nothing (a trial). The read
 * says which: nothing has ever come in, or nothing for what was asked.
 */
export interface ScreenStates {
	nothingYet?: EmptyWords;
	nothingHere?: EmptyWords;
}

/** What a screen's main read says about itself. */
export type ReadState = 'data' | 'nothing-yet' | 'nothing-here';

export interface ScreenDocument {
	/** The document's form. A screen with `shape` also draws its header, waiting and failed. */
	shape?: 1;
	header?: ScreenHeader;
	states?: ScreenStates;
	screen: ScreenName;
	arguments: Record<string, ScreenArgument>;
	root: ViewNode;
}

/** How a document names a word of its module's words. Declared first: `SCREENS` words a document as it loads. */
const TEXT = 'text:';
const FIELD = /^\{\{item\.[a-z][a-z0-9_]*\}\}$/;

/** A JSON file as a document; its shape is checked by the server test, not here. */
const document = (file: unknown) => file as ScreenDocument;

/** Each screen's document, worded in the language of this page load. */
export const SCREENS: Record<ScreenName, ScreenDocument> = {
	'bazdid-overview': document(worded(bazdidOverview, BAZDID)),
	'daftar-table': document(daftarTable),
	'operator-home': document(
		worded(operatorHome, {
			home: HOME,
			inbox: INBOX,
			fleet: FLEET,
			requests: REQUESTS,
			usage: USAGE
		})
	)
};

/**
 * Which screens draw from their document for everyone. All off on merge:
 * turning one on is its own one-line change, after the founder has looked.
 */
export const TREE_SCREENS: Record<SwitchedScreen, boolean> = {
	'bazdid-overview': false,
	'daftar-table': false
};

export const TREE_KEY = 'karb.screens.tree';

/**
 * The document with every `text:a.b` replaced by that word of the module's
 * words, so one document serves every language. A key with no word stays as
 * it is, and `frameErrors` names it.
 */
export function worded<T>(value: T, words: object): T {
	if (typeof value === 'string' && value.startsWith(TEXT)) {
		let at: unknown = words;
		for (const k of value.slice(TEXT.length).split('.')) at = (at as Record<string, unknown> | undefined)?.[k];
		return (typeof at === 'string' ? at : value) as T;
	}
	if (Array.isArray(value)) return value.map((v) => worded(v, words)) as T;
	if (typeof value !== 'object' || value === null) return value;
	return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, worded(v, words)])) as T;
}

/**
 * What is wrong with a worded document of `shape` 1, one sentence each. An
 * unknown key is refused, not skipped. A route draws from the document only
 * when this is empty, so a wrong value leaves today's page, never a blank one.
 */
export function frameErrors(doc: object): string[] {
	const out: string[] = [];
	const object = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);
	const keys = (at: string, v: unknown, known: string[]): Record<string, unknown> => {
		if (!object(v)) {
			out.push(`${at} must be an object.`);
			return {};
		}
		for (const k of Object.keys(v)) if (!known.includes(k)) out.push(`${k} is not a key of ${at}.`);
		return v;
	};
	const words = (at: string, v: unknown, known: string[]) => {
		for (const [k, x] of Object.entries(keys(at, v, known))) {
			if (!known.includes(k)) continue;
			if (typeof x !== 'string' || !x) out.push(`${at}.${k} must be a text key.`);
			// a value from the record is the whole value: no text around it, no second one, no expression
			else if (x.includes('{{') && !FIELD.test(x)) out.push(`${at}.${k} must be words, or one {{item.field}} alone.`);
		}
	};
	const d = keys('the document', doc, ['shape', 'screen', 'arguments', 'header', 'states', 'root']);
	if (d.shape !== 1) out.push('shape must be 1.');
	if (d.header !== undefined) {
		words('header', d.header, ['title', 'description']);
		if (object(d.header) && !('title' in d.header)) out.push('header.title is missing.');
	}
	if (d.states !== undefined) {
		const answers = ['nothingYet', 'nothingHere'];
		for (const [k, v] of Object.entries(keys('states', d.states, answers))) if (answers.includes(k)) words(`states.${k}`, v, ['emptyTitle', 'emptyText']);
	}
	const missing = (v: unknown): void => {
		if (typeof v === 'string' && v.startsWith(TEXT)) out.push(`there are no words for ${v}.`);
		else if (typeof v === 'object' && v !== null) Object.values(v).forEach(missing);
	};
	missing(doc);
	return out;
}

/** The browser's own switch: every screen that has a document draws from it. */
export function localTree(): boolean {
	try {
		return typeof localStorage !== 'undefined' && localStorage.getItem(TREE_KEY) === '1';
	} catch {
		// storage refused (private mode): the switch is off
		return false;
	}
}

export function useTree(screen: SwitchedScreen): boolean {
	return TREE_SCREENS[screen] || localTree();
}

function find(node: ViewNode, id: string): ViewNode | undefined {
	if (node.id === id) return node;
	for (const c of node.children ?? []) {
		const hit = find(c, id);
		if (hit) return hit;
	}
	return undefined;
}

/**
 * The document's tree with the given arguments set, as a copy: the document
 * is never changed. `undefined` leaves an argument unset; a name the
 * document does not declare throws, so a route can set nothing else.
 */
export function fill(doc: ScreenDocument, values: Record<string, unknown> = {}): ViewNode {
	const root = structuredClone(doc.root);
	for (const [name, value] of Object.entries(values)) {
		if (!Object.hasOwn(doc.arguments, name)) throw new Error(`screen ${doc.screen}: no argument ${name}`);
		if (value === undefined) continue;
		const arg = doc.arguments[name];
		const node = find(root, arg.node);
		if (!node) throw new Error(`screen ${doc.screen}: argument ${name} names no node`);
		if (arg.where !== undefined) {
			if (!node.bind) throw new Error(`screen ${doc.screen}: argument ${name} filters a node that reads nothing`);
			node.bind = {
				...node.bind,
				where: { ...node.bind.where, [arg.where]: value }
			};
		} else if (arg.prop !== undefined) {
			node.props = { ...node.props, [arg.prop]: value };
		}
	}
	return root;
}

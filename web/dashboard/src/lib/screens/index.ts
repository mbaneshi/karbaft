/**
 * Screen documents (UI primitives stage 6b-2): the content of a dashboard
 * screen as a view tree (ADR 0047) with declared arguments, shipped with
 * the dashboard as `<screen>.json`. The route keeps the screen's frame (its
 * header, what it loads, its whole-screen waiting, failed and empty states)
 * and hands the tree what it loaded; `ViewTree` draws the content.
 *
 * A document that holds words has an English twin under `en/`, and the
 * visits overview a Portuguese one under `pt/`, chosen by the language of
 * this page load as the message files are. A server test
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
import { LATIN, LOCALE } from '$lib/i18n';
import bazdidOverview from './bazdid-overview.json';
import daftarTable from './daftar-table.json';
import bazdidOverviewEn from './en/bazdid-overview.json';
import operatorHomeEn from './en/operator-home.json';
import operatorHome from './operator-home.json';
import bazdidOverviewPt from './pt/bazdid-overview.json';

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

/**
 * The whole screen's waiting, failed and empty states (a trial). A document
 * that has `states` shows waiting and failed (with "try again") without any
 * word of its own. Empty takes the words a list already uses.
 */
export interface ScreenStates {
	/** The read's fields that are all zero when there is nothing to show. */
	emptyWhenZero?: string[];
	emptyTitle?: string;
	emptyText?: string;
}

export interface ScreenDocument {
	header?: ScreenHeader;
	states?: ScreenStates;
	screen: ScreenName;
	arguments: Record<string, ScreenArgument>;
	root: ViewNode;
}

/** A JSON file as a document; its shape is checked by the server test, not here. */
const document = (file: unknown) => file as ScreenDocument;

/** Each screen's document, in the language of this page load (its twin where one exists; the operator home has no Portuguese one and shows the English). */
export const SCREENS: Record<ScreenName, ScreenDocument> = {
	'bazdid-overview': document({ fa: bazdidOverview, en: bazdidOverviewEn, pt: bazdidOverviewPt }[LOCALE]),
	'daftar-table': document(daftarTable),
	'operator-home': document(LATIN ? operatorHomeEn : operatorHome)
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
 * What is wrong with a document's `header` and `states`, one sentence each.
 * A route draws from them only when this is empty, so a wrong value leaves
 * today's page, never a blank one.
 */
export function frameErrors(doc: { header?: unknown; states?: unknown }): string[] {
	const out: string[] = [];
	const object = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);
	const check = (at: string, v: unknown, words: string[], lists: string[], required: string[]) => {
		if (v === undefined) return;
		if (!object(v)) return void out.push(`${at} must be an object.`);
		for (const [k, x] of Object.entries(v)) {
			if (words.includes(k)) {
				if (typeof x !== 'string' || !x) out.push(`${at}.${k} must be a non-empty text.`);
			} else if (lists.includes(k)) {
				if (!Array.isArray(x) || !x.length || !x.every((f) => typeof f === 'string')) out.push(`${at}.${k} must be a list of field names.`);
			} else out.push(`${at}.${k} is not a key of ${at}.`);
		}
		for (const k of required) if (!(k in v)) out.push(`${at}.${k} is missing.`);
	};
	check('header', doc.header, ['title', 'description'], [], ['title']);
	check('states', doc.states, ['emptyTitle', 'emptyText'], ['emptyWhenZero'], []);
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
			node.bind = { ...node.bind, where: { ...node.bind.where, [arg.where]: value } };
		} else if (arg.prop !== undefined) {
			node.props = { ...node.props, [arg.prop]: value };
		}
	}
	return root;
}

/**
 * Which screens draw from their document, and nothing else: a route that has a
 * drawing of its own asks here, so that with its switch off it loads neither
 * the documents nor what draws them.
 */
import type { SwitchedScreen } from './index';

export const TREE_KEY = 'karb.screens.tree';

/**
 * Which screens draw from their document for everyone. All off on merge:
 * turning one on is its own one-line change, after the founder has looked.
 */
export const TREE_SCREENS: Record<SwitchedScreen, boolean> = {
	'daftar-table': false,
	'shop-categories': false,
	'shop-delivery': false,
	'shop-requests': false,
	'shop-request': false,
	'guide': false,
	'outbox': false,
	translations: false,
	daftar: false,
	'daftar-query': false,
	'shop-category': false,
	'shop-delivery-method': false,
	'appointments-all': false,
	'appointments-past': false,
	'appointments-closed': false,
	'mcp-keys': false,
	'shop-product': false
};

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

/** Where each of those screens stands, so that its drawer can be asked for as the program starts. */
export const STANDS_AT: Record<SwitchedScreen, RegExp> = {
	'daftar-table': /\/daftar\/t\/[^/]+$/,
	'shop-categories': /\/shop\/categories$/,
	'shop-category': /\/shop\/categories\/[^/]+$/,
	'shop-delivery': /\/shop\/delivery$/,
	'shop-delivery-method': /\/shop\/delivery\/[^/]+$/,
	'shop-requests': /\/shop\/requests$/,
	'shop-request': /\/shop\/requests\/[^/]+$/,
	'shop-product': /\/shop\/products\/[^/]+$/,
	guide: /\/guide$/,
	outbox: /\/outbox$/,
	translations: /\/translations$/,
	daftar: /\/daftar$/,
	'daftar-query': /\/daftar\/query$/,
	'appointments-all': /\/appointments\/all$/,
	'appointments-past': /\/appointments\/past$/,
	'appointments-closed': /\/appointments\/closed$/,
	'mcp-keys': /\/mcp$/
};

/** Does the page at this address draw from its document? */
export function treeAt(path: string): boolean {
	return (Object.keys(STANDS_AT) as SwitchedScreen[]).some((name) => STANDS_AT[name].test(path) && useTree(name));
}

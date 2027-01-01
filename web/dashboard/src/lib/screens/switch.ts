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
// On by the founder's yes of 1 January 2027: the pages of which the reviewer
// has written that they are the same as the hand-drawn ones, off and on. The shop's clearer "No access"
// counts as the same (the founder's answer, given to the reviewer).
export const TREE_SCREENS: Record<SwitchedScreen, boolean> = {
	'daftar-table': true,
	'shop-categories': false,
	'shop-delivery': false,
	'shop-requests': false,
	'shop-request': true,
	'guide': true,
	'outbox': true,
	translations: true,
	daftar: true,
	'daftar-query': true,
	'crm-import': false,
	'charges-setup': false,
	'shop-category': true,
	'shop-delivery-method': true,
	'crm-pipeline': false,
	'appointments-day': false,
	'content-week': false,
	'crm-queue': false,
	'modules-list': false,
	'shop-orders': false,
	'shop-product': true,
	'shop-products': true,
	files: true,
	'shop-settings': false,
	'appointments-all': false,
	'appointments-past': false,
	'charges-overview': false,
	'charges-expenses': false,
	'charges-leases': false,
	'appointments-closed': false,
	'mcp-keys': false,
	wallet: true,
	languages: true,
	usage: true,
	'end-users': true,
	sales: true,
	colleagues: true,
	'appointments-settings': true,
	'crm-notice': false,
	'fleet-sites': false,
	'fleet-requests': false,
	plans: false,
	'studio-list': false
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
	'shop-settings': /\/shop\/settings$/,
	'shop-orders': /\/shop\/orders$/,
	'shop-products': /\/shop$/,
	files: /\/files$/,
	guide: /\/guide$/,
	outbox: /\/outbox$/,
	translations: /\/translations$/,
	daftar: /\/daftar$/,
	'daftar-query': /\/daftar\/query$/,
	'crm-import': /\/crm\/import$/,
	'crm-pipeline': /\/crm$/,
	'crm-queue': /\/crm\/queue$/,
	'charges-setup': /\/charges\/setup$/,
	'appointments-day': /\/appointments$/,
	'content-week': /\/content\/week$/,
	'modules-list': /\/modules$/,
	'appointments-all': /\/appointments\/all$/,
	'appointments-past': /\/appointments\/past$/,
	'charges-overview': /\/charges$/,
	'charges-expenses': /\/charges\/expenses$/,
	'charges-leases': /\/charges\/leases$/,
	'appointments-closed': /\/appointments\/closed$/,
	'mcp-keys': /\/mcp$/,
	wallet: /\/wallet$/,
	languages: /\/languages$/,
	usage: /\/usage$/,
	'end-users': /\/end-users$/,
	sales: /\/sales$/,
	colleagues: /\/colleagues$/,
	'appointments-settings': /\/appointments\/settings$/,
	'crm-notice': /\/crm\/notice$/,
	'fleet-sites': /\/fleet$/,
	'fleet-requests': /\/fleet\/requests$/,
	plans: /\/plans$/,
	'studio-list': /\/studio$/
};

/** Does the page at this address draw from its document? */
export function treeAt(path: string): boolean {
	return (Object.keys(STANDS_AT) as SwitchedScreen[]).some((name) => STANDS_AT[name].test(path) && useTree(name));
}

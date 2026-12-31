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
	'crm-import': false,
	'charges-setup': false,
	'shop-category': false,
	'shop-delivery-method': false,
	'crm-pipeline': false,
	'appointments-day': false,
	'content-week': false,
	'crm-queue': false,
	'modules-list': false,
	'shop-orders': false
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

import type { MenuDecl, MenuEntry } from '$lib/menu';
import { SHOP } from './messages';

/**
 * The «فروشگاه» section: products as cards, then categories and purchase
 * requests. Each entry shows only when its type is on for the site (the shop
 * module is enabled and the user may read it), and stands in for that type's
 * generic list in the menu; the generic lists stay at `/e/shop_*`.
 */
const SCREENS: [type: string, entry: Omit<MenuEntry, 'section' | 'replaces'>][] = [
	['shop_product', { label: SHOP.products, href: '/shop', icon: 'images', order: 34 }],
	['shop_category', { label: SHOP.categories, href: '/shop/categories', icon: 'folder', order: 35 }],
	['shop_request', { label: SHOP.requests, href: '/shop/requests', icon: 'envelope', order: 36 }]
];

export const menu: MenuDecl = ({ entities }) =>
	SCREENS.filter(([type]) => entities.some((e) => e.type === type)).map(([type, entry]) => ({
		...entry,
		permission: `${type}:read`,
		section: 'shop' as const,
		replaces: [`/e/${type}`]
	}));

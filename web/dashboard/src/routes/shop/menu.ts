import { allowed, type MenuDecl, type MenuEntry } from '$lib/menu';
import { ORDERS, SHOP } from './messages';
import { newOrders } from './waiting.svelte';

/**
 * The «فروشگاه» section: orders first (with the count of new ones), products
 * as cards, categories, purchase requests, delivery methods and, folded under
 * the section's advanced settings, how orders are paid. Each entry shows only
 * when its type is on for the site (the shop module is enabled and the user
 * may read it), and stands in for that type's generic list in the menu; the
 * generic lists stay at `/e/shop_*`.
 */
type Entry = Omit<MenuEntry, 'section' | 'replaces'>;
const SCREENS: [types: string[], entry: Entry][] = [
	[['shop_order', 'shop_payment_claim'], { label: ORDERS.orders, href: '/shop/orders', icon: 'empty', order: 33, permission: 'shop_order:read' }],
	[['shop_product'], { label: SHOP.products, href: '/shop', icon: 'images', order: 34 }],
	[['shop_category'], { label: SHOP.categories, href: '/shop/categories', icon: 'folder', order: 35 }],
	[['shop_request'], { label: SHOP.requests, href: '/shop/requests', icon: 'envelope', order: 36 }],
	[['shop_delivery_method'], { label: ORDERS.delivery, href: '/shop/delivery', icon: 'map-pin', order: 37, permission: 'shop_delivery_method:read' }],
	[['shop_settings'], { label: ORDERS.settings, href: '/shop/settings', icon: 'settings', order: 38, permission: 'shop_settings:read', advanced: true }]
];

export const menu: MenuDecl = ({ entities, perms }) => {
	const on = (type: string) => entities.some((e) => e.type === type);
	return SCREENS.filter(([types]) => on(types[0])).map(([types, entry]) => ({
		...entry,
		permission: entry.permission ?? `${types[0]}:read`,
		section: 'shop' as const,
		replaces: types.map((t) => `/e/${t}`),
		...(entry.href === '/shop/orders' && allowed(perms, 'shop_order:count') ? { count: newOrders } : {})
	}));
};

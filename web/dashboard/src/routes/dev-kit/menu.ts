import type { MenuDecl } from '$lib/menu';

/**
 * The kit gallery (W1-B) and the catalog (W2-B2, FD-27). In the menu only on
 * the dev server; in a release build the pages are still reachable by URL,
 * for a signed-in user holding `kit:view` (the admin role's `*:*` grants it).
 */
export const menu: MenuDecl = () =>
	import.meta.env.MODE === 'development'
		? [
				{ label: 'کیت طراحی', href: '/dev-kit', icon: 'table', order: 900, permission: 'kit:view', section: 'system' },
				{ label: 'فهرست اجزا', href: '/dev-kit/catalog', icon: 'chart', order: 901, permission: 'kit:view', section: 'system' }
			]
		: [];

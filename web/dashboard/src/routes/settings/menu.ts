import type { MenuDecl } from '$lib/menu';

/** One entry per settings group the server lists, in its order. */
export const menu: MenuDecl = ({ groups }) =>
	groups.map((g) => ({ label: g.label, href: `/settings/${g.group}`, icon: 'settings', order: 10 }));

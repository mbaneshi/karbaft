import type { MenuDecl } from '$lib/menu';

/** One distinct icon per kernel settings group; a module's own group gets the gear. */
export const GROUP_ICONS: Record<string, string> = {
	site: 'globe',
	theme: 'palette',
	brain: 'brain',
	notify: 'bell',
	chrome: 'menu'
};

/** One entry per settings group the server lists, in its order. */
export const menu: MenuDecl = ({ groups }) =>
	groups.map((g) => ({ label: g.label, href: `/settings/${g.group}`, icon: GROUP_ICONS[g.group] ?? 'settings', order: 10 }));

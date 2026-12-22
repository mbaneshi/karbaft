import type { MenuDecl, SectionId } from '$lib/menu';

/** One distinct icon per kernel settings group; a module's own group gets the gear. */
export const GROUP_ICONS: Record<string, string> = {
	site: 'globe',
	theme: 'palette',
	brain: 'brain',
	notify: 'bell',
	chrome: 'menu',
	layout: 'columns'
};

/**
 * Where each kernel group sits in the menu (polish note 26), and its order
 * there: the business profile follows the assistant (30) that reads it, and
 * notifications follow the site's users (57). A module's own group joins «سایت».
 */
export const GROUP_PLACES: Record<string, { section: SectionId; order: number }> = {
	site: { section: 'site', order: 10 },
	theme: { section: 'site', order: 10 },
	chrome: { section: 'site', order: 10 },
	layout: { section: 'site', order: 10 },
	brain: { section: 'assistant', order: 31 },
	notify: { section: 'system', order: 51 }
};

/** One entry per settings group the server lists, in its order. */
export const menu: MenuDecl = ({ groups }) =>
	groups.map((g) => ({
		label: g.label,
		href: `/settings/${g.group}`,
		icon: GROUP_ICONS[g.group] ?? 'settings',
		...(GROUP_PLACES[g.group] ?? { section: 'site', order: 10 })
	}));

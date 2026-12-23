import type { MenuDecl, SectionId } from '$lib/menu';

/** One distinct icon per kernel settings group; a module's own group gets the gear. */
export const GROUP_ICONS: Record<string, string> = {
	site: 'globe',
	theme: 'palette',
	brain: 'brain',
	notify: 'bell',
	chrome: 'menu',
	layout: 'columns',
	ai: 'power',
	brief: 'sun',
	proactive: 'bell'
};

/**
 * Where each kernel group sits in the menu (polish note 26), and its order
 * there: the business profile follows the assistant (30) that reads it, the
 * switch for every model call follows the profile, and notifications follow
 * the site's users (57). A module's own group joins «سایت».
 */
export const GROUP_PLACES: Record<string, { section: SectionId; order: number }> = {
	site: { section: 'site', order: 10 },
	theme: { section: 'site', order: 10 },
	chrome: { section: 'site', order: 10 },
	layout: { section: 'site', order: 10 },
	brain: { section: 'assistant', order: 31 },
	ai: { section: 'assistant', order: 32 },
	notify: { section: 'system', order: 51 },
	brief: { section: 'system', order: 53 },
	proactive: { section: 'system', order: 54 }
};

/** One entry per settings group the server lists, in its order. */
export const menu: MenuDecl = ({ groups }) =>
	groups.map((g) => ({
		label: g.label,
		href: `/settings/${g.group}`,
		icon: GROUP_ICONS[g.group] ?? 'settings',
		...(GROUP_PLACES[g.group] ?? { section: 'site', order: 10 })
	}));

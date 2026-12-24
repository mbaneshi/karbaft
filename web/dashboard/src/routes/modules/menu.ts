import type { MenuDecl } from '$lib/menu';
import { MODULES } from '$lib/messages/modules';

/**
 * The site's features, switched on and off (#366); for whoever may switch
 * them. A locked one keeps an entry of its own.
 */
export const menu: MenuDecl = ({ locked = [] }) =>
	[
		{ label: MODULES.nav, href: '/modules' },
		...locked.map((m) => ({ label: (m.ended ? MODULES.endedNav : MODULES.lockedNav)(m.label), href: `/modules#module-${m.id}` }))
	].map((e) => ({
		...e,
		icon: e.href === '/modules' ? 'list-checks' : undefined,
		order: 56,
		permission: 'modules:write',
		section: 'system' as const
	}));

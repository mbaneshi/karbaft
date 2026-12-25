import type { MenuDecl, MenuEntry } from '$lib/menu';
import { SALES } from '$lib/messages/sales';

/** The sales desk (#377), right after the pipeline's queue (order 23), only with the CRM's deals. */
export const menu: MenuDecl = ({ entities }): MenuEntry[] =>
	entities.some((e) => e.type === 'crm_opportunity')
		? [{ label: SALES.menu, href: '/sales', icon: 'phone', order: 23, permission: 'crm_opportunity:read', section: 'audience' as const }]
		: [];

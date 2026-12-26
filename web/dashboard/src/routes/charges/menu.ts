import type { MenuDecl } from '$lib/menu';
import { CHARGES } from '$lib/messages/charges';

/** The month screen, shown when the rent module is on for the site and the site counts in rial. */
export const menu: MenuDecl = ({ entities, currency }) =>
	currency === 'IRR' && entities.some((e) => e.type === 'charges_building')
		? [{ label: CHARGES.title, href: '/charges', icon: 'wallet', order: 45, permission: 'charges_ledger:read', section: 'money' as const, replaces: ['/e/charges_lease'] }]
		: [];

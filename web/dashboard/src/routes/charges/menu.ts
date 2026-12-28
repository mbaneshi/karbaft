import type { MenuDecl } from '$lib/menu';
import { CHARGES } from '$lib/messages/charges';


/** Which currencies this folder's screens can handle (codes, as the site's `currency`): they count in whole rials. A folder that says nothing handles all. */
export const currencies = ['IRR'];

/** The month screen, shown when the rent module is on for the site. */
export const menu: MenuDecl = ({ entities }) =>
	entities.some((e) => e.type === 'charges_building')
		? [{ label: CHARGES.title, href: '/charges', icon: 'wallet', order: 45, permission: 'charges_ledger:read', section: 'money' as const, replaces: ['/e/charges_lease'] }]
		: [];

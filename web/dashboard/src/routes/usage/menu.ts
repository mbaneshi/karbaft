import type { MenuDecl } from '$lib/menu';
import { USAGE } from '$lib/messages/usage';


/** Which currencies this folder's screens can handle (codes, as the site's `currency`): they count in whole rials. A folder that says nothing handles all. */
export const currencies = ['IRR'];

export const menu: MenuDecl = { label: USAGE.nav, href: '/usage', icon: 'meter', order: 60, permission: 'wallet:read', section: 'money' as const };

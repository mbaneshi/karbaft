import type { MenuDecl } from '$lib/menu';
import { PLANS } from '$lib/messages/plans';


/** Which currencies this folder's screens can handle (codes, as the site's `currency`): they count in whole rials. A folder that says nothing handles all. */
export const currencies = ['IRR'];

export const menu: MenuDecl = { label: PLANS.nav, href: '/plans', icon: 'calendar', order: 72, permission: 'plans:read', section: 'money' as const };

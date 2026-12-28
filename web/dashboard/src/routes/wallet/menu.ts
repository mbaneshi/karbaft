import type { MenuDecl } from '$lib/menu';
import { WALLET } from '$lib/wallet';


/** Which currencies this folder's screens can handle (codes, as the site's `currency`): they count in whole rials. A folder that says nothing handles all. */
export const currencies = ['IRR'];

export const menu: MenuDecl = { label: WALLET.nav, href: '/wallet', icon: 'wallet', order: 70, permission: 'wallet:read', section: 'money' as const };

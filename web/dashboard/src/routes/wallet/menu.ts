import type { MenuDecl } from '$lib/menu';
import { WALLET } from '$lib/wallet';

/** Counts in whole rials: shown only on a site known to be rial. */
export const menu: MenuDecl = ({ currency }) =>
	currency === 'IRR' ? [{ label: WALLET.nav, href: '/wallet', icon: 'wallet', order: 70, permission: 'wallet:read', section: 'money' as const }] : [];

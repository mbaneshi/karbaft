import type { MenuDecl } from '$lib/menu';
import { USAGE } from '$lib/messages/usage';

/** Counts in whole rials: shown only on a site known to be rial. */
export const menu: MenuDecl = ({ currency }) =>
	currency === 'IRR' ? [{ label: USAGE.nav, href: '/usage', icon: 'meter', order: 60, permission: 'wallet:read', section: 'money' as const }] : [];

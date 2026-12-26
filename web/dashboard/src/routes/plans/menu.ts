import type { MenuDecl } from '$lib/menu';
import { PLANS } from '$lib/messages/plans';

/** Counts in whole rials: shown only on a site known to be rial. */
export const menu: MenuDecl = ({ currency }) =>
	currency === 'IRR' ? [{ label: PLANS.nav, href: '/plans', icon: 'calendar', order: 72, permission: 'plans:read', section: 'money' as const }] : [];

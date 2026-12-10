import type { MenuDecl } from '$lib/menu';
import { PLANS } from '$lib/messages/plans';

export const menu: MenuDecl = { label: PLANS.nav, href: '/plans', icon: 'calendar', order: 72, permission: 'plans:read', section: 'money' };

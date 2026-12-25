import type { MenuDecl } from '$lib/menu';
import { USAGE } from '$lib/messages/usage';

export const menu: MenuDecl = { label: USAGE.nav, href: '/usage', icon: 'meter', order: 60, permission: 'wallet:read', section: 'money' };

import type { MenuDecl } from '$lib/menu';
import { PERM_STAFF } from '$lib/api/colleagues';
import { COLLEAGUES } from '$lib/messages/colleagues';

export const menu: MenuDecl = { label: COLLEAGUES.nav, href: '/colleagues', icon: 'identification-badge', order: 79, permission: PERM_STAFF, section: 'system' };

import type { MenuDecl } from '$lib/menu';
import { DAFTAR } from '$lib/messages/daftar';

/** Signed-in users see the catalogue (masked); reveal, export and the query box check their own permissions. */
export const menu: MenuDecl = { label: DAFTAR.nav, href: '/daftar', icon: 'database', order: 55, permission: 'data:tables', section: 'system' };

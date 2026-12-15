import type { MenuDecl } from '$lib/menu';
import { MODULES } from '$lib/messages/modules';

/** The site's features, switched on and off (#366); for whoever may switch them. */
export const menu: MenuDecl = { label: MODULES.nav, href: '/modules', icon: 'list-checks', order: 56, permission: 'modules:write', section: 'system' };

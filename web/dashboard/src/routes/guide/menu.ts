import type { MenuDecl } from '$lib/menu';
import { GUIDE } from '$lib/messages/guide';

/** The owner's guide (#202): plain-language lessons, the same for every role. */
export const menu: MenuDecl = { label: GUIDE.nav, href: '/guide', icon: 'info', order: 5, permission: 'settings:write', section: 'home' };

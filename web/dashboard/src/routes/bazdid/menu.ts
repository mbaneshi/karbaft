import type { MenuDecl } from '$lib/menu';
import { BAZDID } from '$lib/messages/bazdid';

/** Takes the old analytics screen's place (order 40); `/analytics` redirects here. */
export const menu: MenuDecl = { label: BAZDID.nav, href: '/bazdid', icon: 'chart', order: 40, permission: 'analytics:read', section: 'audience' };

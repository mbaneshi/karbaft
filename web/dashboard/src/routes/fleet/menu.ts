import type { MenuDecl } from '$lib/menu';
import { FLEET } from '$lib/messages/fleet';

/** Only on the control room (`/v1/site/info` says so), and only for `fleet:read`. */
export const menu: MenuDecl = (ctx) =>
	ctx.controlRoom
		? [{ label: FLEET.nav, href: '/fleet', icon: 'map-pin', order: 59, permission: 'fleet:read', section: 'audience' }]
		: [];

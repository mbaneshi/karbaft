import type { MenuDecl } from '$lib/menu';
import { FLEET, REQUESTS } from '$lib/messages/fleet';

/** Only on the control room (`/v1/site/info` says so); status for `fleet:read`, demos for `fleet:request`. */
export const menu: MenuDecl = (ctx) =>
	ctx.controlRoom
		? [
				{ label: FLEET.nav, href: '/fleet', icon: 'map-pin', order: 59, permission: 'fleet:read', section: 'audience' },
				{ label: REQUESTS.nav, href: '/fleet/requests', icon: 'plus', order: 61, permission: 'fleet:request', section: 'audience' }
			]
		: [];

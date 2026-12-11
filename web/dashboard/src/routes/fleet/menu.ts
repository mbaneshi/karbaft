import type { MenuDecl } from '$lib/menu';
import { FLEET } from '$lib/messages/fleet';

export const menu: MenuDecl = { label: FLEET.nav, href: '/fleet', icon: 'map-pin', order: 60, section: 'audience' };

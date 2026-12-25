import type { MenuDecl } from '$lib/menu';
import { CHANNELS } from '$lib/messages/channels';

/** The conversations screen, shown when the channels module is on for the site. */
export const menu: MenuDecl = ({ entities }) =>
	entities.some((e) => e.type === 'channels_thread')
		? [{ label: CHANNELS.title, href: '/channels', icon: 'chat', order: 40, permission: 'channels:read', section: 'audience' as const, replaces: ['/e/channels_thread', '/e/channels_message'] }]
		: [];

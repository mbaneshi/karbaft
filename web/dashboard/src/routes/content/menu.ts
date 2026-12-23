import type { MenuDecl } from '$lib/menu';
import { WEEK } from './messages';

/** «برنامهٔ هفته» under «محتوا», only where the content module is on (its record is listed). */
export const menu: MenuDecl = ({ entities }) =>
	entities.some((e) => e.type === 'channel_profile')
		? [{ label: WEEK.title, href: '/content/week', icon: 'calendar', order: 27, section: 'content', permission: 'content:publish' }]
		: [];

import type { MenuDecl } from '$lib/menu';
import { STUDIO } from './messages';

/** «استودیو» under «محتوا», only where the studio module is on (its record is listed). */
export const menu: MenuDecl = ({ entities }) =>
	entities.some((e) => e.type === 'studio_composition')
		? [{ label: STUDIO.title, href: '/studio', icon: 'images', order: 28, section: 'content', permission: 'studio_composition:read' }]
		: [];
